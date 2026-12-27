use super::*;

pub(super) fn dificuldade(
    db: &Connection,
    conta: i64,
    lote: Option<&Lote>,
    resposta: String,
) -> Result<String> {
    if db.execute("INSERT OR IGNORE INTO dificuldades VALUES(?)", [conta])? == 1 {
        return Ok(resposta);
    }
    let dica = lote.map(dica).unwrap_or_else(|| {
        "Diga “sim” para agrupar ou “não” para manter as lojas separadas.".into()
    });
    let aviso = if resposta.contains("Nada foi alterado") && !resposta.contains('?') {
        resposta
    } else {
        "A pendência continua aberta.".into()
    };
    Ok(format!("{aviso} {dica} Se preferir, use /cancelar."))
}

fn dica(l: &Lote) -> String {
    use Pergunta::*;
    match l.pergunta {
        Preco(a, n) | Base(a, n) => {
            let i = &l.compras[a].itens[n];
            let base = match i.unidade.as_deref() {
                Some("g" | "kg") => "por kg",
                Some("ml" | "L") => "por litro",
                _ => "cada",
            };
            if matches!(l.pergunta, Preco(..)) {
                format!("Para {}, mande o valor. Exemplos: “30 no total” ou “15 {base}”.", i.nome())
            } else {
                format!("Para {}, diga “total” ou “{base}”.", i.nome())
            }
        }
        Animal(..) => "Diga a espécie, por exemplo “de boi” ou “de porco”.".into(),
        Nome(..) => "Mande só o nome completo, por exemplo “coxão mole”.".into(),
        Loja(_) | Escolher(_) => "Responda só com o nome da loja, incluindo a filial.".into(),
        Desfazer => "Indique uma loja pelo nome ou número, ou diga “todas”.".into(),
        Dados | Outra => "Informe a loja, o item e o dado que falta, por exemplo “no Sul, o arroz foi 20 no total”.".into(),
        Repetir => "Diga “sim” se for outra compra ou “não” para manter só a anterior.".into(),
        Alterar(_) => "Diga “sim” para aprovar a prévia ou “não” para descartá-la.".into(),
        Local(..) | Produto(..) => "Diga “sim” para aceitar a grafia ou “não” para manter a original.".into(),
    }
}

fn posicao_isolada(alvo: &str) -> Option<usize> {
    let posicao = alvo
        .strip_prefix("a ")
        .or_else(|| alvo.strip_prefix("o "))
        .unwrap_or(alvo);
    if posicao.contains(' ') {
        return None;
    }
    ordem(posicao)
}

// Só redirecionar uma troca simples. Reconstituir a partir do grupo ativo,
// sem transportar preço, quantidade ou outros efeitos da linha anterior.
fn redirecionar(l: &Lote, mut original: Lote, alvo: &str) -> Option<(Lote, String)> {
    let n = posicao_isolada(alvo)?;
    let [previa] = l.compras.as_slice() else {
        return None;
    };
    let [c] = original.compras.as_mut_slice() else {
        return None;
    };
    if previa.itens.len() != c.itens.len() || original.total != l.total || l.efeito.is_some() {
        return None;
    }
    let antigo = unico(
        c.itens
            .iter()
            .zip(&previa.itens)
            .enumerate()
            .filter(|(_, (a, b))| a.produto != b.produto)
            .map(|(k, _)| k),
    )?;
    let mut sem_troca = previa.clone();
    let novo = sem_troca.itens[antigo]
        .produto
        .replace(c.itens[antigo].produto.clone()?)?;
    if serde_json::to_value(sem_troca).ok()? != serde_json::to_value(&*c).ok()? {
        return None;
    }
    let i = c.itens.get_mut(n)?;
    if chave(i.nome()) == chave(&novo) {
        return None;
    }
    let efeito = format!("Trocar {} por {novo}", i.nome());
    i.produto = Some(novo);
    original.alteradas.push(0);
    Some((original, efeito))
}

fn complemento_kg(t: &str, atual: Option<Quantidade>) -> Option<Quantidade> {
    let quantidade = |s: &str| decimal(s, 3).or_else(|| evidencia::extenso(s).map(|n| n * 1000));
    let t = t
        .strip_prefix("sim, ")
        .or_else(|| t.strip_prefix("isso ai, "))?;
    let t = t.strip_prefix("mas ").unwrap_or(t);
    let t = t
        .strip_prefix("foram ")
        .or_else(|| t.strip_prefix("era "))
        .or_else(|| t.strip_prefix("eram "))?;
    let t = if let Some((inicio, anterior)) = t.split_once(" e nao ") {
        if quantidade(anterior)? != atual?.0 {
            return None;
        }
        inicio
    } else {
        t
    };
    let sem_meio = t.strip_suffix(" e meio").unwrap_or(t);
    let s = sem_meio
        .strip_suffix("kg")
        .or_else(|| sem_meio.strip_suffix("quilos"))
        .or_else(|| sem_meio.strip_suffix("quilo"))?;
    let q = quantidade(s.trim())?;
    if sem_meio != t {
        if q % 1000 != 0 {
            return None;
        }
        return q.checked_add(500).map(Quantidade);
    }
    Some(Quantidade(q))
}

pub(super) fn base_curta(t: &str) -> Option<(Base, Option<String>)> {
    Some(match t.strip_prefix("era ").unwrap_or(t) {
        "tudo" | "total" | "no total" | "pelo item todo" => (Base::Item, None),
        "cada" | "por unidade" => (Base::Unidade, None),
        "o quilo" | "por quilo" | "kg" | "o kg" | "por kg" => (Base::Medida, Some("kg".into())),
        "o litro" | "por litro" => (Base::Medida, Some("L".into())),
        _ => return None,
    })
}
pub(super) fn com_animal(i: &Item, corte: &str, animal: &str) -> String {
    let extra = i
        .nome()
        .split_whitespace()
        .filter(|s| {
            !chave(corte)
                .split_whitespace()
                .any(|p| p == produtos::normal(s))
        })
        .collect::<Vec<_>>()
        .join(" ");
    format!("{corte} de {animal} {extra}").trim().into()
}
pub(super) fn valor_e_unidade(t: &str) -> Option<(i64, &str)> {
    let s = t.strip_prefix("r$").unwrap_or(t).trim_start();
    let (valor, resto) = s.split_at(
        s.find(|x: char| !x.is_ascii_digit() && !matches!(x, '.' | ','))
            .unwrap_or(s.len()),
    );
    Some((evidencia::dinheiro(valor)?, resto.trim()))
}
fn preencher_preco(c: &mut Compra, t: &str) -> bool {
    let Some(n) = unico(
        c.itens
            .iter()
            .enumerate()
            .filter(|(_, i)| i.preco.is_none())
            .map(|(n, _)| n),
    ) else {
        return false;
    };
    let i = &mut c.itens[n];
    let Some((p, resto)) = valor_e_unidade(t) else {
        return false;
    };
    let base = match resto {
        "tudo" | "no total" | "total" => Base::Item,
        "cada" | "por unidade" => Base::Unidade,
        "" if i.quantidade == Some(Quantidade(1000)) => Base::Item,
        "" => Base::Incerta,
        "o kg" | "o quilo" | "por kg" | "por quilo" | "/kg" => {
            i.cotacao = Some("kg".into());
            Base::Medida
        }
        "o litro" | "por litro" | "/l" => {
            i.cotacao = Some("L".into());
            Base::Medida
        }
        _ => return false,
    };
    if base != Base::Medida {
        i.cotacao = None;
    }
    i.base = Some(base);
    i.preco = Some(p);
    true
}
pub(super) fn direta(
    db: &Connection,
    conta: i64,
    hoje: NaiveDate,
    l: &mut Lote,
    texto: &str,
    t: &str,
) -> Result<Option<String>> {
    use Pergunta::*;
    let repetir = || Ok(Some(l.frase.clone()));
    if matches!(t, "nao sei" | "nao lembro" | "nao entendi" | "talvez") {
        return repetir();
    }
    match l.pergunta.clone() {
        Escolher(i) => {
            let nome = t
                .strip_prefix("a do ")
                .or_else(|| t.strip_prefix("a da "))
                .unwrap_or(t);
            let Some(a) = unico(
                l.compras
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| {
                        c.local.as_deref().map(chave).as_deref() == Some(nome)
                            && c.itens
                                .iter()
                                .any(|x| produtos::normal(x.nome()) == produtos::normal(i.nome()))
                    })
                    .map(|(a, _)| a),
            ) else {
                return repetir();
            };
            let referencia = format!("no {nome} {}", chave(i.nome()));
            let c = Compra {
                alvo: Some(a + 1),
                itens: vec![*i],
                ..Default::default()
            };
            if !matches!(aplicar(l, vec![c], &referencia, None), Ok(None)) {
                return Ok(Some(ALVO.into()));
            }
        }
        Dados if l.total.is_some() && t.starts_with("o total geral foi ") => {
            let Some(p) = t
                .strip_prefix("o total geral foi ")
                .and_then(evidencia::dinheiro)
            else {
                return Ok(None);
            };
            l.total = Some(p);
        }
        Desfazer => {
            let n = unico(
                l.compras
                    .iter()
                    .enumerate()
                    .filter(|(n, c)| {
                        t == format!("{}", n + 1) || c.local.as_ref().is_some_and(|s| chave(s) == t)
                    })
                    .map(|(n, _)| n),
            );
            if n.is_none() && t != "todas" {
                return repetir();
            }
            return Ok(Some(desfazer(db, conta, l, n)?));
        }
        Alterar(_) if t.starts_with("sim, mas troca so ") => {
            let alvo = t.strip_prefix("sim, mas troca so ").unwrap();
            let Some((mut nova, efeito)) = redirecionar(l, ultima(db, conta)?, alvo) else {
                return repetir();
            };
            if nova.validar(hoje).is_err() {
                return repetir();
            }
            let frase = nova.previa(&efeito);
            return Ok(Some(nova.perguntar(db, conta, Alterar(efeito), frase)?));
        }
        Alterar(_) | Repetir => match opcao(texto, false) {
            Some(true) => (),
            Some(false) => {
                limpar(db, conta)?;
                return Ok(Some("Cancelei. Nada foi alterado.".into()));
            }
            None => return repetir(),
        },
        Produto(a, n, termo, id, nome) => {
            let i = &mut l.compras[a].itens[n];
            if let Some(s) = t.strip_prefix("nao, quis dizer ") {
                if !produtos::nome_exato(db, conta, s)? {
                    return repetir();
                }
                i.produto = Some(s.into())
            } else {
                let sim = if let Some(q) = complemento_kg(t, i.quantidade) {
                    if i.unidade.as_deref() != Some("kg") {
                        return repetir();
                    }
                    i.quantidade = Some(q);
                    true
                } else if let Some(sim) = opcao(texto, true) {
                    sim
                } else if let Some(raca @ ("angus" | "hereford" | "nelore" | "wagyu")) =
                    t.strip_prefix("sim, mas e ")
                {
                    if nome
                        .split_whitespace()
                        .any(|s| evidencia::variante(&chave(s)))
                    {
                        return repetir();
                    }
                    i.produto = Some(format!("{nome} {raca}"));
                    return Ok(Some(concluir(db, conta, hoje, l)?));
                } else {
                    return repetir();
                };
                if sim {
                    i.produto = Some(nome)
                }
                l.termos.push((termo, sim.then_some(id)));
            }
        }
        Local(a, x, y) => {
            let sim = if let Some(q) = complemento_kg(t, l.compras[a].itens[0].quantidade) {
                let itens = &mut l.compras[a].itens;
                if itens.len() != 1 || itens[0].unidade.as_deref() != Some("kg") {
                    return repetir();
                }
                itens[0].quantidade = Some(q);
                true
            } else if let Some(sim) = opcao(texto, true) {
                sim
            } else {
                return repetir();
            };
            l.compras[a].local = Some(if sim { y.clone() } else { x.clone() });
            l.locais.push((x, y, sim));
        }
        Animal(a, n, corte) => {
            let s = t.strip_prefix("e ").unwrap_or(t);
            let animal = match s.strip_prefix("de ").unwrap_or(s) {
                "boi" | "gado" | "bovina" | "bovino" | "vaca" | "res" => "boi",
                "porco" | "suino" | "suina" => "porco",
                "galinha" | "frango" | "galeto" => "frango",
                x @ ("cordeiro" | "carneiro" | "ovelha" | "peru" | "pato") => x,
                _ => return Ok(None),
            };
            let i = &mut l.compras[a].itens[n];
            i.produto = Some(com_animal(i, &corte, animal));
        }
        Base(a, n) => {
            let i = &mut l.compras[a].itens[n];
            let Some((base, cotacao)) = base_curta(t) else {
                return Ok(None);
            };
            i.base = Some(base);
            i.cotacao = cotacao;
        }
        Loja(a) => {
            let b = unico(
                l.compras
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| {
                        c.local
                            .as_ref()
                            .is_some_and(|s| chave(s) == t.trim_start_matches("no "))
                    })
                    .map(|(n, _)| n),
            );
            if let Some(b) = b {
                let mut i = l.compras[a].itens.remove(0);
                i.linha = None;
                l.compras[b].itens.push(i);
                if l.compras[a].itens.is_empty() {
                    l.compras.remove(a);
                }
            } else {
                return Ok(None);
            }
        }
        Nome(a, n) => {
            if !produtos::nome_exato(db, conta, t)? {
                return repetir();
            }
            l.compras[a].itens[n].produto = Some(texto.into())
        }
        Preco(a, n) => {
            let c = &mut l.compras[a];
            if c.itens[n].preco.is_some() || !preencher_preco(c, t) {
                return Ok(None);
            }
        }
        Dados if l.compras.len() == 1 => {
            let c = &mut l.compras[0];
            if let Some(p) = t
                .strip_prefix("errei, ")
                .unwrap_or(t)
                .strip_prefix("o total foi ")
                .and_then(evidencia::dinheiro)
                && c.itens.len() == 1
                && c.itens[0].subtotal_informado.is_some()
            {
                c.itens[0].subtotal_informado = Some(p);
            } else if let Some((alvo, preco)) = t.split_once(" foi ")
                && let Some(n) = posicao_isolada(alvo)
                && let Some(i) = c.itens.get_mut(n)
                && let Some(p) = evidencia::dinheiro(preco)
                && i.base == Some(crate::compra::Base::Item)
            {
                i.preco = Some(p)
            } else if let Some(p) = t.strip_prefix("o total foi ").and_then(evidencia::dinheiro) {
                c.total_informado = Some(p)
            } else if let Some(precos) = t
                .split(" e ")
                .map(evidencia::dinheiro)
                .collect::<Option<Vec<_>>>()
                .filter(|v| {
                    v.len() > 1
                        && v.len() == c.itens.len()
                        && c.itens.iter().all(|i| i.preco.is_none())
                })
            {
                for (i, p) in c.itens.iter_mut().zip(precos) {
                    i.preco = Some(p);
                    i.base = Some(crate::compra::Base::Item)
                }
            } else if !preencher_preco(c, t) {
                return Ok(None);
            }
        }
        _ => return Ok(None),
    }
    Ok(Some(concluir(db, conta, hoje, l)?))
}
