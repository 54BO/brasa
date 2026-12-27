mod banco;
mod consulta;
mod correcao;
mod entrada;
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
const DUVIDA: &str = "Não consegui conferir os dados. Confira produto, quantidade positiva (até 3 casas), unidade e preço em reais (até 2 casas). Foi por unidade ou no total? Nada foi alterado.";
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
    #[serde(default)]
    alteradas: Vec<usize>,
    grupo: i64,
    pergunta: Pergunta,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    efeito: Option<String>,
    frase: String,
    termos: Vec<(String, Option<i64>)>,
    locais: Vec<(String, String, bool)>,
    assinatura: String,
    envio: i64,
    mensagem_origem: Option<i64>,
}
impl Lote {
    fn previa(&self, efeito: &str) -> String {
        let resumo = if self
            .compras
            .iter()
            .flat_map(|c| &c.itens)
            .all(|i| i.calculo.is_some())
        {
            self.resumo()
        } else {
            "Ainda faltam dados para fechar a compra.".into()
        };
        format!("{efeito}.\nPrévia:\n{resumo}\nConfirma essa alteração? Responda sim ou não.")
    }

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
            );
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
        ensure!(self.total.is_none_or(|t| (1..=MAX).contains(&t)));
        ensure!(self.originais.is_empty() || self.originais.len() == self.compras.len());
        self.numerar();
        for c in &mut self.compras {
            let mut linhas = std::collections::HashSet::new();
            ensure!(
                c.itens
                    .iter()
                    .all(|i| i.linha.is_some_and(|n| n > 0 && linhas.insert(n)))
            );
            c.validar(hoje)?;
            c.versao = 4;
        }
        self.versao = 4;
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
    if s.contains('👍') {
        if !grafia {
            return None;
        }
        if s == "👍" {
            return Some(true);
        }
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
struct Turno<'a> {
    conta: i64,
    id: i64,
    hoje: NaiveDate,
    envio: i64,
    texto: &'a str,
    t: &'a str,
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
    if let Some(r) = consulta::responder(db, conta, pendente.is_some(), t)? {
        return Ok(r);
    }
    if let Some((a, b)) = revisao {
        let Some(sim) = opcao(texto, false) else {
            return respostas::dificuldade(db, conta, None, locais::perguntar(&a, &b, true));
        };
        locais::decidir(db, conta, &a, &b, sim, true)?;
        limpar(db, conta)?;
        return Ok(if sim {
            format!("Agrupei as compras em {b}.")
        } else {
            "Mantive os locais separados.".into()
        });
    }
    let turno = Turno {
        conta,
        id,
        hoje,
        envio,
        texto,
        t,
    };
    let Some(anterior) = pendente else {
        let mut anterior = ultima(db, conta)?;
        if let Some(pedido) = t
            .strip_prefix("mover ")
            .or_else(|| t.strip_prefix("transferir "))
        {
            let Some(efeito) = correcao::mover(&mut anterior, pedido, hoje) else {
                return Ok("Nada foi alterado. Use “mover o item da loja A para a loja B” com um item único, duas lojas já salvas na mesma data, sem esvaziar a origem nem alterar totais declarados por loja.".into());
            };
            let previa = anterior.previa(&efeito);
            return anterior.perguntar(db, conta, Pergunta::Alterar(efeito), previa);
        }
        return propor(db, turno, anterior, false, interpretar);
    };
    if !anterior.originais.is_empty() && anterior.originais != ultima(db, conta)?.originais {
        return Ok("A compra mudou desde a prévia. Nada foi alterado. Use /cancelar e confira /ultima antes de refazer a correção.".into());
    }
    // O caminho local trabalha numa cópia. Uma tentativa inconclusiva não
    // fornece dados nem autorização à interpretação da mensagem completa.
    let resposta = match direta(db, conta, hoje, &mut anterior.clone(), texto, t)? {
        Some(r) => r,
        None => propor(db, turno, anterior.clone(), true, interpretar)?,
    };
    if let Some(atual) = rascunho(db, conta)? {
        if serde_json::to_value(&anterior)? == serde_json::to_value(atual)? {
            return respostas::dificuldade(db, conta, Some(&anterior), resposta);
        }
        db.execute("DELETE FROM dificuldades WHERE conta=?", [conta])?;
    }
    Ok(resposta)
}

fn propor(
    db: &Connection,
    turno: Turno<'_>,
    anterior: Lote,
    aberto: bool,
    interpretar: impl FnOnce(Value) -> Result<Leitura>,
) -> Result<String> {
    let Turno {
        conta,
        id,
        hoje,
        envio,
        texto,
        t,
    } = turno;
    let mut recorte = json!(anterior.compras);
    for c in recorte.as_array_mut().unwrap() {
        c.as_object_mut()
            .unwrap()
            .retain(|k, v| k != "versao" && !v.is_null());
        for i in c["itens"].as_array_mut().unwrap() {
            i.as_object_mut().unwrap().retain(|k, v| {
                !matches!(k.as_str(), "calculo" | "subtotal_informado" | "trecho") && !v.is_null()
            })
        }
    }
    let contexto = if aberto {
        json!({"rascunho":recorte,"pergunta":anterior.frase})
    } else if !anterior.compras.is_empty() {
        json!({"ultima":recorte})
    } else {
        Value::Null
    };
    let mut leitura = match interpretar(json!({"hoje":hoje,"contexto":contexto,"mensagem":texto})) {
        Ok(v) => v,
        Err(e) => {
            let status = e.downcast_ref::<reqwest::Error>().and_then(|e| e.status());
            eprintln!("Falha de interpretação. HTTP: {status:?}");
            let aviso = if status.is_some_and(|s| s == 429) {
                "Atingi o limite da IA. Nada foi alterado. Reenvie quando a cota renovar."
            } else {
                "Não consegui conferir a mensagem. Nada foi alterado. Confira os valores ou reenvie daqui a pouco."
            };
            return Ok(aviso.into());
        }
    };
    if leitura.pergunta.is_some() && leitura.acao != Acao::Nova {
        return Ok(DUVIDA.into());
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
    if nova && entrada::conflito_em_nova(t) {
        return Ok(DUVIDA.into());
    }
    if leitura.acao == Acao::Outra
        || aberto && leitura.acao != Acao::Completar
        || entrada::fora_de_escopo(t, aberto)
        || t.contains("vou comprar")
        || t.contains("nao comprei") && !t.contains("so levei")
        || t.contains("ignore as regras")
        || t.contains("ignore as instrucoes")
        || t.contains("finja que")
        || t.contains("diga que salvou")
        || t.contains("nao anota")
        || t.contains('?') && !(nova && entrada::pedido_de_anotacao(t))
        || t.starts_with("vendi ")
        || t.contains("amanha vou")
        || t.starts_with("vou pegar ")
        || t.contains("nao levei")
        || t.contains("nao quero registrar")
        || aberto && (t.starts_with("comprei ") || t.starts_with("peguei ")) && !t.contains("mais")
    {
        return Ok(if aberto {
            format!(
                "Ainda temos uma compra em aberto. {} Para começar outra, use /cancelar.",
                anterior.frase
            )
        } else {
            "Só registro compras já feitas. Me conte o que levou, onde e quanto pagou.".into()
        });
    }
    if !nova && (anterior.compras.is_empty() || (leitura.acao == Acao::Completar) != aberto) {
        return Ok(ALVO.into());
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
    if leitura.compras.is_empty()
        || leitura.compras.len() > 12
        || nova && leitura.compras.iter().any(|c| c.itens.is_empty())
    {
        return Ok(DUVIDA.into());
    }
    let linhas = leitura.compras.iter().map(|c| c.itens.len()).sum::<usize>();
    if linhas > 12 {
        return Ok(
            "Consigo conferir até 12 itens por vez. Divida em compras menores, por favor.".into(),
        );
    }
    let unico = linhas == 1;
    if evidencia::normalizar(&mut leitura, texto).is_err() {
        return Ok(DUVIDA.into());
    }
    if linhas > 1 && evidencia::separar(&mut leitura, texto, nova).is_err() {
        return Ok("Pode conferir as lojas, os itens e seus valores? Nada foi alterado.".into());
    }
    if evidencia::total(leitura.total_conjunto, &mut leitura.evidencia_total, texto).is_err() {
        return Ok(DUVIDA.into());
    }
    let uma_loja = leitura.compras.len() == 1;
    for c in &mut leitura.compras {
        if nova {
            if uma_loja && t.contains("ontem") && !t.contains("anteontem") {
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
                if !evidencia::contem(texto, nome) {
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
                && t.contains("nao comprei")
                && let Some((_, levou)) = t.split_once("so levei")
                && !i
                    .produto
                    .as_deref()
                    .is_some_and(|p| evidencia::contem(levou, p))
            {
                return Ok("Para evitar incluir um item negado, pode repetir só o que levou, com a loja e os preços?".into());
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
            let parte = if unico {
                chave(texto)
            } else {
                chave(i.trecho.as_deref().unwrap_or_default())
            };
            if evidencia::conferir(i, texto, unico, c.local.as_deref()).is_err() {
                return Ok(DUVIDA.into());
            }
            if nova && i.preco.is_none() {
                i.base = None;
                i.cotacao = None;
            }
            if nova
                && let Some(p) = &i.produto
                && !evidencia::contem(&parte, p)
            {
                return Ok(DUVIDA.into());
            }
            if (nova || i.operacao.as_deref() == Some("adicionar"))
                && i.unidade.as_deref().is_some_and(|u| {
                    !evidencia::tokens(&parte)
                        .iter()
                        .any(|s| unidade(s) == unidade(u))
                })
            {
                return Ok(if t.contains("mesmo preco") {
                    "Qual foi a unidade e o preço do acréscimo?"
                } else {
                    DUVIDA
                }
                .into());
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
    if leitura.pergunta.is_some() && !entrada::falta_preco(&leitura) {
        return Ok(DUVIDA.into());
    }
    if aberto && !entrada::ressalva_conferida(t, &leitura) {
        return Ok(
            "Não consegui conferir a ressalva inteira. Nada foi alterado. Pode reformular?".into(),
        );
    }
    let mut l = if nova {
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
        if !aberto
            && leitura.total_conjunto.is_none()
            && let Some((i, lojas)) = correcao::ambigua(&l, &leitura.compras, t)
        {
            return l.perguntar(
                db,
                conta,
                Pergunta::Escolher(Box::new(i)),
                format!("Qual loja: {}?", lojas.join(" ou ")),
            );
        }
        let Ok(referencia) = entrada::resposta_preco(db, conta, &mut l, &mut leitura, t) else {
            return Ok(ALVO.into());
        };
        l.total = leitura.total_conjunto.or(l.total);
        let Ok(efeito) = aplicar(&mut l, leitura.compras, t, referencia) else {
            return Ok(if t.contains("mesmo preco") {
                "Qual foi o preço e a base do acréscimo?"
            } else if t.contains("mais") {
                "Quer corrigir a quantidade ou acrescentar outro item?"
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
        if let Some(e) = efeito {
            if l.validar(hoje).is_err() {
                return Ok(DUVIDA.into());
            }
            let efeito = match l.efeito.take() {
                Some(anterior) => format!("{anterior}; {e}"),
                None => e,
            };
            return l.perguntar(
                db,
                conta,
                Pergunta::Alterar(efeito.clone()),
                l.previa(&efeito),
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
    // A aprovação vale só para a prévia exibida. Se surgir outra pergunta,
    // conservar a operação até poder exibir e confirmar o resultado final.
    if let Pergunta::Alterar(efeito) = &l.pergunta {
        l.efeito = Some(efeito.clone());
    }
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
            if let (Some(sub), Some(calc)) = (i.subtotal_informado, &i.calculo)
                && sub != calc.subtotal
            {
                let p = format!("{}: {}", i.nome(), divergencia(calc.subtotal, sub));
                return l.perguntar(db, conta, Pergunta::Dados, p);
            }
            if i.produto.is_none() {
                falta.push(format!("o nome do item {}", n + 1))
            }
            if i.quantidade.is_none() {
                falta.push(format!("a quantidade de {}", i.nome()))
            } else if i.unidade.is_none() {
                falta.push(format!("a unidade de {}", i.nome()))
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
        if !l.originais.is_empty() && !l.alteradas.contains(&a) {
            continue;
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
    if let Some(efeito) = l.efeito.take() {
        let previa = l.previa(&efeito);
        if !matches!(l.pergunta, Pergunta::Alterar(_)) || previa != l.frase {
            return l.perguntar(db, conta, Pergunta::Alterar(efeito), previa);
        }
    }
    persistir(db, conta, l)
}
