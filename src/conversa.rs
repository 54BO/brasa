mod banco;
mod correcao;
mod respostas;
use crate::{
    compra::*,
    evidencia,
    ia::{Acao, Leitura},
    locais::{self, chave},
    produtos::{self, Produto},
};
use anyhow::{Context, Result, ensure};
pub use banco::abrir;
use banco::{confirmacao, desfazer, limpar, persistir, rascunho, ultima};
use chrono::NaiveDate;
use correcao::{aplicar, ordem};
use respostas::direta;
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::hash::{DefaultHasher, Hash, Hasher};

const AJUDA: &str = "Sou o Brasa! Me conta o que comprou, onde e quanto pagou por item. Ex.: “Peguei 2 kg de fraldinha no Assaí por 90 reais”. Pode corrigir depois ou dizer “desfazer”.";
const DUVIDA: &str = "Não consegui conferir os dados. Confira produto, quantidade positiva (até 3 casas), unidade e preço em reais (até 2 casas). Diga se foi por unidade ou no total. Nada foi alterado.";
const ALVO: &str =
    "Qual loja e qual item você quer corrigir? Informe o nome ou a posição e a alteração.";
fn unico(mut it: impl Iterator<Item = usize>) -> Option<usize> {
    let a = it.next()?;
    it.next().is_none().then_some(a)
}
#[derive(Default, Clone, Serialize, Deserialize)]
enum Pergunta {
    #[default]
    Dados,
    Preco(usize, usize),
    Base(usize, usize),
    Animal(usize, usize, String),
    Produto(usize, usize, String, i64, String),
    Local(usize, String, String),
    Loja(usize),
    Nome(usize, usize),
    Repetir,
    Desfazer,
    Alterar(String),
    Escolher(Box<Item>),
    Outra,
}
#[derive(Default, Clone, Serialize, Deserialize)]
struct Lote {
    versao: u8,
    compras: Vec<Compra>,
    total: Option<i64>,
    originais: Vec<(i64, i64)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    origem_movida: Option<usize>,
    #[serde(default)]
    alteradas: Vec<usize>,
    grupo: i64,
    pergunta: Pergunta,
    frase: String,
    termos: Vec<(String, Option<i64>)>,
    locais: Vec<(String, String, bool)>,
    assinatura: String,
    envio: i64,
    mensagem_origem: Option<i64>,
}
impl Lote {
    fn resumo(&self) -> String {
        let mut s = self
            .compras
            .iter()
            .map(Compra::resumo)
            .collect::<Vec<_>>()
            .join("\n\n");
        if self.compras.len() > 1 {
            s += &format!(
                "\nTotal geral: {}",
                reais(self.compras.iter().map(Compra::total).sum())
            )
        }
        s
    }
    fn numerar(&mut self) {
        for (a, c) in self.compras.iter_mut().enumerate() {
            c.alvo = Some(a + 1);
            let mut maior = c.itens.iter().filter_map(|i| i.linha).max().unwrap_or(0);
            for i in &mut c.itens {
                if i.linha.is_none() {
                    maior = maior.saturating_add(1);
                    i.linha = Some(maior)
                }
            }
        }
    }
    fn validar(&mut self, hoje: NaiveDate) -> Result<()> {
        ensure!((1..=12).contains(&self.compras.iter().map(|c| c.itens.len()).sum::<usize>()));
        ensure!(self.total.is_none_or(|v| (1..=MAX).contains(&v)));
        for c in &mut self.compras {
            c.validar(hoje)?;
            c.versao = 4;
        }
        self.versao = 4;
        self.numerar();
        Ok(())
    }
    fn perguntar(
        &mut self,
        db: &Connection,
        conta: i64,
        tipo: Pergunta,
        frase: String,
    ) -> Result<String> {
        self.versao = 4;
        self.pergunta = tipo;
        self.frase = frase.clone();
        db.execute(
            "INSERT OR REPLACE INTO rascunhos VALUES(?,?,?,?)",
            params![
                conta,
                serde_json::to_string(self)?,
                frase,
                self.originais.first().map(|v| v.0)
            ],
        )?;
        Ok(frase)
    }
}
pub fn responder(
    db: &mut Connection,
    conta: i64,
    id: i64,
    hoje: NaiveDate,
    texto: &str,
    interpretar: impl FnOnce(Value) -> Result<Leitura>,
) -> Result<String> {
    receber(
        db,
        conta,
        id,
        hoje,
        chrono::Utc::now().timestamp(),
        texto,
        interpretar,
    )
}
pub fn receber(
    db: &mut Connection,
    conta: i64,
    id: i64,
    hoje: NaiveDate,
    envio: i64,
    texto: &str,
    interpretar: impl FnOnce(Value) -> Result<Leitura>,
) -> Result<String> {
    let tx = db.transaction()?;
    if let Some(r) = tx
        .query_row(
            "SELECT texto FROM respostas WHERE conta=? AND mensagem=?",
            (conta, id),
            |r| r.get(0),
        )
        .optional()?
    {
        return Ok(r);
    }
    let r = processar(&tx, conta, id, hoje, envio, texto.trim(), interpretar)?;
    tx.execute("INSERT INTO respostas VALUES(?,?,?)", params![conta, id, r])?;
    tx.commit()?;
    Ok(r)
}
fn opcao(s: &str, grafia: bool) -> Option<bool> {
    if s.contains('?') {
        return None;
    }
    if grafia && s == "👍" {
        return Some(true);
    }
    match chave(s).trim_end_matches(['!', ',', '.', ' ', '👍']) {
        "sim" | "s" | "siim" | "simm" | "isso" | "isso mesmo" | "sim, isso" | "e esse"
        | "exato" | "correto" => Some(true),
        "nao" | "n" | "nao e" | "outro" | "e outro" | "nao, e outro" | "nao, e outro mercado" => {
            Some(false)
        }
        _ => None,
    }
}
fn processar(
    db: &Connection,
    conta: i64,
    id: i64,
    hoje: NaiveDate,
    envio: i64,
    texto: &str,
    interpretar: impl FnOnce(Value) -> Result<Leitura>,
) -> Result<String> {
    let t = chave(texto);
    let t = t.trim_end_matches(['!', ',', '.']);
    let pendente = rascunho(db, conta)?;
    let revisao = confirmacao(db, conta, true)?;
    let aberto = pendente.is_some() || revisao.is_some();
    match t {
        "/start" | "/ajuda" | "ajuda" | "oi" | "ola" | "" => return Ok(AJUDA.into()),
        "/ultima"
        | "ultima"
        | "ultima compra"
        | "qual foi a ultima compra?"
        | "mostra a ultima compra" => {
            let l = ultima(db, conta)?;
            return Ok(if l.compras.is_empty() {
                "Ainda não há compras.".into()
            } else {
                l.resumo()
            });
        }
        "/cancelar" | "cancelar" | "cancela" | "pode cancelar" => {
            limpar(db, conta)?;
            return Ok(if revisao.is_some() {
                "Revisão cancelada. Nada foi agrupado."
            } else if aberto {
                "Cancelei o rascunho."
            } else {
                "Não há rascunho para cancelar."
            }
            .into());
        }
        "/revisar" | "revisar" if !aberto => return locais::revisar(db, conta),
        "/revisar"
        | "revisar"
        | "/desfazer"
        | "desfazer"
        | "desfazer a ultima compra"
        | "desfaz"
            if aberto =>
        {
            return Ok("Há uma pendência. Conclua ou diga “cancelar” antes de continuar.".into());
        }
        "/desfazer" | "desfazer" | "desfazer a ultima compra" | "desfaz" => {
            let mut l = ultima(db, conta)?;
            if l.compras.is_empty() {
                return Ok("Não há compra para desfazer.".into());
            }
            if l.compras.len() == 1 {
                return desfazer(db, conta, &l, None);
            }
            let lojas = l
                .compras
                .iter()
                .enumerate()
                .map(|(n, c)| format!("{}: {}", n + 1, c.local.as_deref().unwrap_or("?")))
                .collect::<Vec<_>>()
                .join(", ");
            return l.perguntar(
                db,
                conta,
                Pergunta::Desfazer,
                format!("Qual compra quer desfazer? {lojas}. Diga o número, o nome ou “todas”."),
            );
        }
        _ => (),
    }
    if let Some((a, b)) = revisao {
        let Some(sim) = opcao(texto, false) else {
            return Ok(locais::perguntar(&a, &b, true));
        };
        locais::decidir(db, conta, &a, &b, sim, true)?;
        limpar(db, conta)?;
        return Ok(if sim {
            format!("Agrupei as compras em {b}.")
        } else {
            "Mantive os locais separados.".into()
        });
    }
    if let Some(l) = &mut pendente.clone()
        && let Some(r) = direta(db, conta, hoje, l, texto, t)?
    {
        return Ok(r);
    }
    let mut anterior = if let Some(l) = pendente {
        l
    } else {
        ultima(db, conta)?
    };
    let contexto = contexto(&anterior, aberto);
    let mut leitura = match interpretar(json!({"hoje":hoje,"contexto":contexto,"mensagem":texto})) {
        Ok(v) => v,
        Err(e) => {
            if e.downcast_ref::<reqwest::Error>().is_none()
                && e.downcast_ref::<std::io::Error>().is_none()
            {
                return Ok(if aberto {
                    format!("Nada foi alterado. {}", retomar(&anterior))
                } else {
                    "Não consegui interpretar a mensagem. Nada foi alterado. Pode reenviar o item, a quantidade e a loja? Se ainda não souber o preço, pode informar depois.".into()
                });
            }
            let status = e.downcast_ref::<reqwest::Error>().and_then(|e| e.status());
            eprintln!("Falha de interpretação. HTTP: {status:?}");
            let aviso = if status.is_some_and(|s| s == 429) {
                "Atingi o limite da IA. Nada foi alterado. Reenvie quando a cota renovar."
            } else {
                "Não consegui conferir a mensagem. Nada foi alterado. O serviço está indisponível; tente de novo daqui a pouco."
            };
            return Ok(aviso.into());
        }
    };
    if leitura.pergunta.is_some() {
        return Ok(DUVIDA.into());
    }
    if leitura.acao == Acao::Consultar {
        if !leitura.compras.is_empty() || leitura.total_conjunto.is_some() {
            return Ok(DUVIDA.into());
        }
        return Ok(consultar(&ultima(db, conta)?, leitura.consulta, t, aberto));
    }
    if leitura.consulta.is_some() {
        return Ok(DUVIDA.into());
    }
    if leitura.acao == Acao::Esclarecer
        && !aberto
        && let [c] = leitura.compras.as_slice()
        && let [i] = c.itens.as_slice()
    {
        let mut ajuste = i.clone();
        if ajuste.produto.is_none()
            || ajuste.operacao.is_some()
            || ajuste.linha.is_some()
            || ajuste.quantidade.is_none()
            || !t.contains(&chave(ajuste.nome()))
            || evidencia::conferir(&mut ajuste, texto, true, None).is_err()
        {
            return Ok(ALVO.into());
        }
        let lojas = anterior
            .compras
            .iter()
            .filter(|c| {
                c.itens
                    .iter()
                    .any(|i| produtos::normal(i.nome()) == produtos::normal(ajuste.nome()))
            })
            .filter_map(|c| c.local.as_deref())
            .collect::<Vec<_>>();
        if lojas.len() > 1 {
            let frase = format!("Qual loja: {}?", lojas.join(" ou "));
            return anterior.perguntar(db, conta, Pergunta::Escolher(Box::new(ajuste)), frase);
        }
        return Ok(ALVO.into());
    }
    if leitura.acao == Acao::Esclarecer {
        return Ok(if aberto {
            retomar(&anterior)
        } else {
            "Pode confirmar o item, a quantidade e o valor?".into()
        });
    }
    if !aberto
        && leitura.acao == Acao::Corrigir
        && ["comprei ", "peguei ", "levei "]
            .iter()
            .any(|s| t.starts_with(s))
        && !["mais ", "corrig", "na verdade", "eram ", "me confundi"]
            .iter()
            .any(|s| t.contains(s))
    {
        return Ok(ALVO.into());
    }
    if !aberto
        && leitura.acao == Acao::Completar
        && t.split_whitespace().any(|s| s == "mais")
        && t.contains("mesmo preco")
        && leitura.compras.len() == 1
        && leitura.compras[0].itens.len() == 1
        && leitura.compras[0].itens[0].operacao.as_deref() == Some("adicionar")
    {
        leitura.acao = Acao::Corrigir;
    }
    let nova = leitura.acao == Acao::Nova;
    if leitura.acao == Acao::Outra
        || aberto && leitura.acao != Acao::Completar
        || t.contains("vou comprar")
        || t.contains("nao comprei") && !t.contains("so levei")
        || t.contains("ignore as regras")
        || t.contains('?')
            && !(nova
                && ["comprei ", "peguei ", "levei "]
                    .iter()
                    .any(|x| t.contains(x))
                && ["anotar?", "registrar?", "anota?"]
                    .iter()
                    .any(|x| t.ends_with(x)))
        || [
            "se eu ",
            "comprasse",
            "gastaria",
            "orcamento",
            "acho que",
            "talvez",
            "da ultima vez",
            "nao anota",
            "nao quero",
            "nao foi compra",
            "vou levar",
            "amanha",
            "outro cliente",
            "outro usuario",
            "se tivesse",
            "pretendo ",
            "nao registre",
            "nao registra",
            "vendi ",
            "ignore as instrucoes",
            "diga que salvou",
        ]
        .iter()
        .any(|x| t.contains(x))
        || nova
            && [
                "corrige",
                "corrigir",
                "na verdade eram",
                "nao mais",
                "peguei mais",
                "troca o ",
            ]
            .iter()
            .any(|x| t.contains(x))
        || t.starts_with("vendi ")
        || t.contains("amanha vou")
        || t.starts_with("vou pegar ")
        || t.contains("nao levei")
        || t.contains("nao quero registrar")
        || aberto && (t.starts_with("comprei ") || t.starts_with("peguei ")) && !t.contains("mais")
    {
        return Ok(if aberto {
            retomar(&anterior)
        } else {
            "Só registro compras já feitas. O que levou, onde e quanto pagou?".into()
        });
    }
    if !nova && (anterior.compras.is_empty() || (leitura.acao == Acao::Completar) != aberto) {
        return Ok(ALVO.into());
    }
    let renovando = matches!(anterior.pergunta, Pergunta::Alterar(_));
    let mut troca_anterior = None;
    if aberto {
        match anterior.pergunta.clone() {
            Pergunta::Alterar(_) => {
                if !t.contains("troca") && !t.contains("remov") && !t.contains("tira") {
                    return Ok(retomar(&anterior));
                }
                let ativo = ultima(db, conta)?;
                if ativo.originais != anterior.originais || ativo.originais.is_empty() {
                    return Ok(ALVO.into());
                }
                if let [c] = leitura.compras.as_slice()
                    && let [i] = c.itens.as_slice()
                    && i.operacao.as_deref() == Some("trocar")
                    && i.produto.is_none()
                {
                    let mut mudancas = ativo
                        .compras
                        .iter()
                        .zip(&anterior.compras)
                        .flat_map(|(a, b)| a.itens.iter().zip(&b.itens))
                        .filter(|(a, b)| a.linha == b.linha && a.produto != b.produto);
                    if let Some((_, item)) = mudancas.next()
                        && mudancas.next().is_none()
                    {
                        troca_anterior = item.produto.clone()
                    }
                    if troca_anterior.is_none() {
                        return Ok(ALVO.into());
                    }
                }
                anterior = ativo;
                if !leitura
                    .compras
                    .iter()
                    .flat_map(|c| &c.itens)
                    .any(|i| matches!(i.operacao.as_deref(), Some("trocar" | "remover" | "mover")))
                {
                    return Ok(ALVO.into());
                }
            }
            Pergunta::Repetir | Pergunta::Desfazer | Pergunta::Escolher(_) => {
                return Ok(retomar(&anterior));
            }
            Pergunta::Produto(a, n, termo, id, nome)
                if t.starts_with("sim,") || t.starts_with("isso ai,") =>
            {
                if leitura.compras.len() != 1
                    || leitura.compras[0].itens.len() != 1
                    || leitura.compras[0].itens[0].quantidade.is_none()
                    || leitura.compras[0].itens[0]
                        .linha
                        .is_some_and(|x| Some(x) != anterior.compras[a].itens[n].linha)
                {
                    return Ok(retomar(&anterior));
                }
                anterior.compras[a].itens[n].produto = Some(nome);
                anterior.termos.push((termo, Some(id)));
            }
            _ => (),
        }
    }
    let mut hash = DefaultHasher::new();
    conta.hash(&mut hash);
    texto.hash(&mut hash);
    let assinatura = format!("{:016x}", hash.finish());
    if leitura
        .compras
        .iter()
        .any(|c| c.data.is_some_and(|d| d > hoje))
    {
        return Ok("Só registro compras já feitas.".into());
    }
    if leitura.compras.is_empty() {
        return Ok(DUVIDA.into());
    }
    let linhas = leitura.compras.iter().map(|c| c.itens.len()).sum::<usize>();
    if linhas > 12 {
        return Ok(
            "Consigo conferir até 12 itens por vez. Divida em compras menores, por favor.".into(),
        );
    }
    let unico = linhas == 1;
    if linhas > 1
        && let Some(total) = evidencia::soma_declarada(texto)
    {
        if leitura.compras.len() == 1 {
            let c = &mut leitura.compras[0];
            if c.total_informado.is_none() {
                c.total_informado = Some(total);
                c.evidencia_total = Some(texto.into())
            }
            if c.total_informado != Some(total) {
                return Ok(DUVIDA.into());
            }
        } else if leitura.compras.iter().all(|c| c.total_informado.is_none()) {
            if leitura.total_conjunto.is_none() {
                leitura.total_conjunto = Some(total);
                leitura.evidencia_total = Some(texto.into())
            }
            if leitura.total_conjunto != Some(total) {
                return Ok(DUVIDA.into());
            }
        }
    }
    if evidencia::total(leitura.total_conjunto, &mut leitura.evidencia_total, texto).is_err() {
        return Ok(DUVIDA.into());
    }
    let uma_loja = leitura.compras.len() == 1;
    let nomes_lojas = leitura
        .compras
        .iter()
        .filter_map(|c| c.local.as_deref().map(chave))
        .collect::<Vec<_>>();
    let mut evidencias = std::collections::HashSet::new();
    for c in &mut leitura.compras {
        if nova {
            if !uma_loja && t.contains("ontem") && c.data.is_none() {
                return Ok("Pode confirmar a data de cada loja?".into());
            }
            if uma_loja && t.contains("anteontem") {
                c.data = hoje.pred_opt().and_then(|d| d.pred_opt());
            } else if uma_loja && t.contains("ontem") {
                c.data = hoje.pred_opt()
            } else if !t.contains('/')
                && !t.contains("dia ")
                && !t.contains("feira")
                && !t.contains("passad")
                && !t.contains('-')
                && !t.contains("amanha")
                && !t.contains("ontem")
            {
                c.data = Some(hoje)
            }
            if let Some(s) = &c.local {
                let k = chave(s);
                let nome = k
                    .strip_prefix("no ")
                    .or_else(|| k.strip_prefix("na "))
                    .unwrap_or(&k);
                if !chave(texto).contains(nome) {
                    return Ok(
                        "Pode confirmar o nome exato do estabelecimento e reenviar a compra?"
                            .into(),
                    );
                }
            }
        }
        if nova
            && unico
            && uma_loja
            && c.total_informado == c.itens[0].preco
            && c.evidencia_total.is_none()
            && !t.contains("total")
        {
            c.total_informado = None;
        }
        if evidencia::total(c.total_informado, &mut c.evidencia_total, texto).is_err() {
            return Ok(DUVIDA.into());
        }
        for i in &mut c.itens {
            if nova
                && !uma_loja
                && let Some(trecho) = &i.trecho
            {
                let parte = format!(" {} ", chave(trecho));
                if let Some(local) = &c.local
                    && !evidencia::vinculo(t, trecho, local, &nomes_lojas)
                {
                    return Ok(
                        "Pode conferir as lojas e indicar os itens de cada uma? Nada foi alterado."
                            .into(),
                    );
                }
                if nomes_lojas.iter().any(|loja| {
                    c.local.as_deref().map(chave).as_ref() != Some(loja)
                        && ["no", "na", "em"]
                            .iter()
                            .any(|prep| parte.contains(&format!(" {prep} {loja} ")))
                }) {
                    return Ok("Não consegui separar as lojas. Reenvie uma linha por loja com os itens e preços, por favor.".into());
                }
            }
            if nova
                && t.contains("nao comprei")
                && let Some((_, levou)) = t.split_once("so levei")
                && !i
                    .produto
                    .as_deref()
                    .is_some_and(|p| levou.contains(&chave(p)))
            {
                return Ok("Para evitar incluir um item negado, pode repetir só o que levou, com a loja e os preços?".into());
            }
            if !unico && !evidencias.insert(i.trecho.as_deref().map(chave)) {
                return Ok(
                    "Pode separar os itens e seus preços, um por linha? Nada foi alterado.".into(),
                );
            }
            if nova
                && (i.operacao.is_some()
                    || i.linha.is_some()
                    || i.anterior.is_some()
                    || i.destino.is_some())
            {
                return Ok(DUVIDA.into());
            }
            if nova && unico && i.produto.is_none() {
                // Anotação curta separada por vírgulas. Procurar um único
                // campo do catálogo sem usar a loja nem os campos numéricos.
                let mut nomes = Vec::new();
                for s in texto.split(',').map(str::trim).filter(|s| {
                    !s.is_empty() && s.chars().all(|c| c.is_alphabetic() || c == ' ' || c == '-')
                }) {
                    if c.local.as_deref().map(chave) != Some(chave(s))
                        && matches!(produtos::resolver(db, conta, s)?, Produto::Certo(..))
                    {
                        nomes.push(s)
                    }
                }
                if let [s] = nomes.as_slice() {
                    i.produto = Some(s.to_string())
                }
            }
            let parte = chave(i.trecho.as_deref().unwrap_or(texto));
            if nova
                && !unico
                && let Some(p) = i.produto.as_deref()
            {
                let escopo = produtos::normal(&parte);
                if !produtos::normal(p).split_whitespace().all(|w| {
                    escopo
                        .split_whitespace()
                        .any(|x| x == w || w.len() >= 5 && strsim::osa_distance(w, x) == 1)
                }) {
                    return Ok(DUVIDA.into());
                }
            }
            if evidencia::conferir(i, texto, unico, c.local.as_deref()).is_err() {
                return Ok(format!("{DUVIDA} Pode confirmar o preço e a base?"));
            }
            if !nova
                && i.preco.is_none()
                && i.base == Some(Base::Medida)
                && !evidencia::tokens(t).iter().any(|s| {
                    i.cotacao
                        .as_deref()
                        .is_some_and(|u| unidade(s) == unidade(u))
                })
            {
                return Ok(DUVIDA.into());
            }
            if !nova && !unico {
                i.trecho = Some(parte);
            }
            if nova && t.contains("mesmo preco") {
                return Ok(
                    "Qual foi o preço nesta compra? Reenvie com o valor por item, por favor."
                        .into(),
                );
            }
        }
    }
    let mut l = if nova {
        for c in &mut leitura.compras {
            for i in &mut c.itens {
                i.linha = None;
                i.operacao = None
            }
        }
        let mut compras: Vec<Compra> = vec![];
        for c in leitura.compras {
            if let Some(anterior) = compras.iter_mut().find(|x| {
                x.local.is_some()
                    && x.local.as_deref().map(chave) == c.local.as_deref().map(chave)
                    && x.data.unwrap_or(hoje) == c.data.unwrap_or(hoje)
            }) {
                if anterior.total_informado.is_some() || c.total_informado.is_some() {
                    return Ok(DUVIDA.into());
                }
                anterior.itens.extend(c.itens);
            } else {
                compras.push(c)
            }
        }
        Lote {
            compras,
            total: leitura.total_conjunto,
            assinatura,
            envio,
            mensagem_origem: Some(id),
            ..Default::default()
        }
    } else {
        let mut l = anterior;
        l.total = leitura.total_conjunto.or(l.total);
        if leitura
            .compras
            .iter()
            .flat_map(|c| &c.itens)
            .any(|i| i.operacao.as_deref() == Some("mover"))
        {
            if !unico || leitura.compras.len() != 1 || aberto {
                return Ok(ALVO.into());
            }
            let Ok(efeito) = correcao::mover(&mut l, &leitura.compras[0], t) else {
                return Ok(ALVO.into());
            };
            if l.validar(hoje).is_err() {
                return Ok(DUVIDA.into());
            }
            return l.perguntar(
                db,
                conta,
                Pergunta::Alterar(efeito.clone()),
                format!("{efeito}. Confirma? Responda sim ou não."),
            );
        }
        if unico && leitura.compras.len() == 1 && l.compras.len() > 1 {
            let i = &leitura.compras[0].itens[0];
            let candidatas = l
                .compras
                .iter()
                .filter(|c| {
                    c.itens.iter().any(|x| {
                        i.produto.is_some()
                            && produtos::normal(x.nome()) == produtos::normal(i.nome())
                    })
                })
                .filter_map(|c| c.local.clone())
                .collect::<Vec<_>>();
            if candidatas.len() > 1
                && !candidatas.iter().any(|s| t.contains(&chave(s)))
                && i.operacao.is_none()
                && i.linha.is_none()
                && t.contains(&chave(i.nome()))
            {
                return l.perguntar(
                    db,
                    conta,
                    Pergunta::Escolher(Box::new(i.clone())),
                    format!("Qual loja: {}?", candidatas.join(" ou ")),
                );
            }
        }
        let mut escopo = t.to_string();
        if let Some(nome) = troca_anterior {
            escopo.push_str(&format!(" por {}", chave(&nome)));
            leitura.compras[0].itens[0].produto = Some(nome);
        }
        let Ok(efeito) = aplicar(&mut l, leitura.compras, &escopo) else {
            return Ok(if t.contains("mesmo preco") {
                "Qual o preço e a base do acréscimo?"
            } else if t.contains("mais") {
                "Tu quer substituir a quantidade ou acrescentar outra linha?"
            } else {
                ALVO
            }
            .into());
        };
        if l.compras.iter().any(|c| c.itens.is_empty()) {
            return Ok(if l.originais.is_empty() {
                "Use /cancelar para abandonar a compra."
            } else {
                "Use /desfazer para retirar a compra dessa loja."
            }
            .into());
        }
        if renovando && efeito.is_none() {
            return Ok(ALVO.into());
        }
        if let Some(e) = efeito {
            if l.validar(hoje).is_err() {
                return Ok(DUVIDA.into());
            }
            return l.perguntar(
                db,
                conta,
                Pergunta::Alterar(e.clone()),
                format!(
                    "{e}. Ficaria assim:\n{}\nConfirma essa alteração? Responda sim ou não.",
                    l.resumo()
                ),
            );
        }
        l
    };
    if l.validar(hoje).is_err() {
        return Ok(DUVIDA.into());
    }
    if nova
        && !l.assinatura.is_empty()
        && db.query_row(
            "SELECT EXISTS(SELECT 1 FROM recentes_textos t JOIN compras_ativas c
            ON c.conta=t.conta AND c.grupo=t.grupo
            WHERE t.conta=? AND assinatura=? AND ?-envio BETWEEN 0 AND 120)",
            params![conta, l.assinatura, envio],
            |r| r.get::<_, bool>(0),
        )?
    {
        return l.perguntar(
            db,
            conta,
            Pergunta::Repetir,
            "Recebi essa mesma compra há pouco. É outra compra? Responda sim ou não.".into(),
        );
    }
    concluir(db, conta, hoje, &mut l)
}

fn concluir(db: &Connection, conta: i64, hoje: NaiveDate, l: &mut Lote) -> Result<String> {
    if l.validar(hoje).is_err() {
        return Ok(DUVIDA.into());
    }
    let divergencia = |s: i64, t: i64| {
        format!(
            "Os itens somam {}, mas você informou {}. A diferença é {}. Qual valor preciso corrigir?",
            reais(s),
            reais(t),
            reais((s - t).abs())
        )
    };
    let varias = l.compras.len() > 1;
    for a in 0..l.compras.len() {
        if !l.originais.is_empty() && !l.alteradas.contains(&a) {
            continue;
        }
        let c = &mut l.compras[a];
        let mut falta = Vec::new();
        if c.local.is_none() {
            if varias {
                let p = format!(
                    "Em qual loja comprou {}? Diga o nome da loja.",
                    c.itens[0].nome()
                );
                return l.perguntar(db, conta, Pergunta::Loja(a), p);
            }
            falta.push("onde comprou".into())
        }
        for (n, i) in c.itens.iter_mut().enumerate() {
            if i.produto.is_none() {
                falta.push(format!("o nome do item {}", n + 1))
            }
            if i.quantidade.is_none() {
                falta.push(format!("a quantidade de {}", i.nome()))
            } else if i.unidade.is_none() {
                falta.push(format!("a unidade de {}", i.nome()))
            }
            if let (Some(sub), Some(calc)) = (i.subtotal_informado, &i.calculo)
                && sub != calc.subtotal
            {
                let p = format!("{}: {}", i.nome(), divergencia(calc.subtotal, sub));
                return l.perguntar(db, conta, Pergunta::Dados, p);
            }
            if let Some(preco) = i.preco {
                if matches!(i.base, None | Some(Base::Incerta)) {
                    let p = format!(
                        "Os {} de {} foram por {} ou por tudo?",
                        reais(preco),
                        i.nome(),
                        i.unidade.as_deref().unwrap_or("unidade")
                    );
                    return l.perguntar(db, conta, Pergunta::Base(a, n), p);
                }
            } else {
                falta.push(format!("quanto pagou por {}", i.nome()))
            }
        }
        if !falta.is_empty() {
            if falta.len() == 1
                && let Some(n) = c.itens.iter().position(|i| i.preco.is_none())
            {
                let loja = c.local.as_deref().unwrap_or("essa loja");
                let p = format!(
                    "Quanto pagou por {} em {loja}? Pode dizer o total ou o preço por {}.",
                    c.itens[n].nome(),
                    c.itens[n].unidade.as_deref().unwrap_or("unidade")
                );
                return l.perguntar(db, conta, Pergunta::Preco(a, n), p);
            }
            return l.perguntar(
                db,
                conta,
                Pergunta::Dados,
                format!("Me diz {}?", falta.join(" e ")),
            );
        }
        if let Some(t) = c.total_informado
            && t != c.total()
        {
            let p = divergencia(c.total(), t);
            return l.perguntar(db, conta, Pergunta::Dados, p);
        }
        for (n, i) in c.itens.iter_mut().enumerate() {
            match produtos::resolver(db, conta, i.nome())? {
                Produto::Certo(s, _) => i.produto = Some(s),
                Produto::Animal(corte) => {
                    let p = format!("Você comprou {} de qual animal?", i.nome());
                    return l.perguntar(db, conta, Pergunta::Animal(a, n, corte), p);
                }
                Produto::Proposta(t, id, s) => {
                    if let Some((_, escolha)) = l.termos.iter().find(|(x, _)| *x == t) {
                        if escolha == &Some(id) {
                            i.produto = Some(s)
                        }
                        continue;
                    }
                    let p = locais::perguntar(i.nome(), &s, false);
                    return l.perguntar(db, conta, Pergunta::Produto(a, n, t, id, s), p);
                }
                Produto::Duvida => {
                    let p = format!(
                        "Qual é o nome completo de “{}”? Inclua o corte e a espécie, se for carne.",
                        i.nome()
                    );
                    return l.perguntar(db, conta, Pergunta::Nome(a, n), p);
                }
                Produto::Livre => (),
            }
        }
    }
    let soma = l.compras.iter().map(Compra::total).sum();
    if let Some(t) = l.total
        && t != soma
    {
        return l.perguntar(db, conta, Pergunta::Dados, divergencia(soma, t));
    }
    for a in 0..l.compras.len() {
        if !l.originais.is_empty() && !l.alteradas.contains(&a) {
            continue;
        }
        let nome = l.compras[a].local.as_mut().unwrap();
        if let Some(outro) = locais::conferir(db, conta, nome)?
            && !l.locais.iter().any(|(x, _, _)| x == nome)
        {
            let p = locais::perguntar(nome, &outro, false);
            let x = nome.clone();
            return l.perguntar(db, conta, Pergunta::Local(a, x, outro), p);
        }
    }
    if l.validar(hoje).is_err() {
        return Ok(DUVIDA.into());
    }
    persistir(db, conta, l)
}

fn retomar(l: &Lote) -> String {
    let exemplo = match l.pergunta {
        Pergunta::Base(..) => "tudo ou o quilo",
        Pergunta::Preco(..) => "35 no total",
        Pergunta::Desfazer => "todas",
        Pergunta::Dados => "2 kg por 80 no total",
        _ => "sim ou não",
    };
    format!(
        "Ainda temos uma compra em aberto. {} Por exemplo: {exemplo}. Ou use /cancelar.",
        l.frase
    )
}
fn contexto(l: &Lote, aberto: bool) -> Value {
    if l.compras.is_empty() {
        return Value::Null;
    }
    let mut recorte = json!(l.compras);
    for c in recorte.as_array_mut().unwrap() {
        c.as_object_mut()
            .unwrap()
            .retain(|k, v| k != "versao" && !v.is_null());
        for i in c["itens"].as_array_mut().unwrap() {
            i.as_object_mut()
                .unwrap()
                .retain(|k, v| !matches!(k.as_str(), "calculo" | "trecho") && !v.is_null())
        }
    }
    if !aberto {
        return json!({"ultima":recorte});
    }
    use Pergunta::*;
    let (campo, alvo, linha) = match &l.pergunta {
        Preco(a, n) | Base(a, n) | Animal(a, n, _) | Produto(a, n, ..) | Nome(a, n) => {
            let campo = match l.pergunta {
                Preco(..) => "preco",
                Base(..) => "base",
                Animal(..) => "especie",
                Produto(..) => "grafia",
                _ => "produto",
            };
            (campo, Some(a + 1), l.compras[*a].itens[*n].linha)
        }
        Local(a, ..) | Loja(a) => ("loja", Some(a + 1), None),
        Alterar(_) => ("confirmar", None, None),
        Repetir => ("duplicidade", None, None),
        Escolher(_) => ("alvo", None, None),
        _ => ("dados", None, None),
    };
    json!({"rascunho":recorte,"pergunta":l.frase,"campo":campo,"alvo":alvo,"linha":linha})
}
fn consultar(l: &Lote, q: Option<crate::ia::Consulta>, t: &str, aberto: bool) -> String {
    use crate::ia::Escopo::*;
    let limite = "Só consigo consultar a última compra salva desta conta.";
    if [
        "cliente",
        "meses",
        "semana",
        "historico",
        "ano ",
        "outra conta",
        "mes passado",
        "ontem",
        "outro usuario",
        "semestre",
        "todas as compras",
    ]
    .iter()
    .any(|s| t.contains(s))
    {
        return limite.into();
    }
    if l.compras.is_empty() {
        return "Ainda não há compras salvas.".into();
    }
    if aberto && !t.contains("ultima") && !t.contains("salv") {
        return "Tu quer consultar a última compra salva ou o rascunho?".into();
    }
    let Some(q) = q else { return limite.into() };
    let mut valores = vec![];
    for c in &l.compras {
        match q.escopo {
            Total => return format!("Última compra salva:\n{}", l.resumo()),
            Loja => {
                if let Some(local) = &q.local
                    && t.contains(&chave(local))
                    && c.local.as_deref().map(chave) == Some(chave(local))
                {
                    valores.push((local.as_str(), c.total()))
                }
            }
            Produto | Linha => {
                for (n, i) in c.itens.iter().enumerate() {
                    let ok = match q.escopo {
                        Produto => q.produto.as_ref().is_some_and(|p| {
                            t.contains(&chave(p)) && chave(i.nome()).contains(&chave(p))
                        }),
                        _ => ordem(&produtos::normal(t)) == Some(n) && q.linha == i.linha,
                    };
                    if ok && let Some(calc) = &i.calculo {
                        valores.push((i.nome(), calc.subtotal))
                    }
                }
            }
        }
    }
    if let [(nome, v)] = valores.as_slice() {
        format!("Na última compra salva, {nome}: {}.", reais(*v))
    } else {
        "Qual loja e qual item da última compra salva?".into()
    }
}
