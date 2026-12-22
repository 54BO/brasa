use super::*;

fn complemento_kg(t: &str) -> Option<Quantidade> {
    let t = t.strip_prefix("sim, ")?.trim_start_matches("mas ");
    let t = t
        .strip_prefix("foram ")
        .or_else(|| t.strip_prefix("eram "))?;
    let s = t.strip_suffix("kg").or_else(|| t.strip_suffix("quilos"))?;
    decimal(s.trim(), 3).map(Quantidade)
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
    let s = t.trim_start_matches("r$").trim_start();
    let (valor, resto) = s.split_at(
        s.find(|x: char| !x.is_ascii_digit() && !matches!(x, '.' | ','))
            .unwrap_or(s.len()),
    );
    let Some(p) = evidencia::dinheiro(valor) else {
        return false;
    };
    let mut cotacao = None;
    let base = match resto.trim() {
        "tudo" | "no total" | "total" => Base::Item,
        "cada" | "por unidade" => Base::Unidade,
        "" if i.quantidade == Some(Quantidade(1000)) => Base::Item,
        "" => Base::Incerta,
        "o kg" | "o quilo" | "por kg" | "por quilo" | "/kg" => {
            cotacao = Some("kg".into());
            Base::Medida
        }
        "o litro" | "por litro" | "/l" => {
            cotacao = Some("L".into());
            Base::Medida
        }
        _ => return false,
    };
    i.cotacao = cotacao;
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
    if matches!(l.pergunta, Produto(..) | Local(..)) && matches!(t, "sim?" | "talvez" | "nao sei") {
        let repetida=db.query_row("select count(*) from (select texto from respostas where conta=? order by rowid desc limit 2) where texto=?",(conta,&l.frase),|r|r.get::<_,usize>(0))?;
        return Ok(Some(if repetida >= 2 {
            retomar(l)
        } else {
            l.frase.clone()
        }));
    }
    let aviso = retomar(l);
    let repetir = || Ok(Some(aviso.clone()));
    if t.contains('?') || t.starts_with("quanto ") {
        return Ok(None);
    }
    match l.pergunta.clone() {
        Escolher(i) => {
            let nome = t.trim_start_matches("a do ").trim_start_matches("a da ");
            let Some(a) = unico(
                l.compras
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| c.local.as_deref().map(chave).as_deref() == Some(nome))
                    .map(|(a, _)| a),
            ) else {
                return repetir();
            };
            let txt = format!("no {nome} {}", chave(i.nome()));
            if !matches!(
                aplicar(
                    l,
                    vec![Compra {
                        alvo: Some(a + 1),
                        itens: vec![*i],
                        ..Default::default()
                    }],
                    &txt
                ),
                Ok(None)
            ) {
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
        Alterar(_) | Repetir => match opcao(texto, false) {
            Some(true) => (),
            Some(false) => {
                limpar(db, conta)?;
                return Ok(Some("Cancelei. Nada foi alterado.".into()));
            }
            None if t.contains("mas") || t.contains("sim,") || t.starts_with("nao,") => {
                return Ok(None);
            }
            None => return repetir(),
        },
        Produto(a, n, termo, id, nome) => {
            let i = &mut l.compras[a].itens[n];
            if let Some(marca) = t.strip_prefix("sim, mas e ").filter(|s| {
                s.split_whitespace().count() == 1
                    && s.chars().all(char::is_alphabetic)
                    && !matches!(
                        *s,
                        "outro" | "outra" | "nao" | "diferente" | "errado" | "mais" | "menos"
                    )
            }) {
                i.produto = Some(format!(
                    "{nome} {}",
                    texto.split_whitespace().last().unwrap_or(marca)
                ));
                l.termos.push((termo, Some(id)));
            } else if let Some(s) = t.strip_prefix("nao, quis dizer ").filter(|s| {
                !s.is_empty()
                    && s.chars().all(|c| c.is_alphabetic() || c == ' ')
                    && !s.contains(" mas ")
                    && !s.contains(" e ")
            }) {
                i.produto = Some(s.into())
            } else {
                let sim = if let Some(q) = complemento_kg(t) {
                    if i.unidade.as_deref() != Some("kg") {
                        return repetir();
                    }
                    i.quantidade = Some(q);
                    true
                } else if let Some(sim) = opcao(texto, true) {
                    sim
                } else {
                    return Ok(None);
                };
                if sim {
                    i.produto = Some(nome)
                }
                l.termos.push((termo, sim.then_some(id)));
            }
        }
        Local(a, x, y) => {
            let sim = if let Some(q) = complemento_kg(t) {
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
            let extra = i
                .nome()
                .split_whitespace()
                .filter(|s| {
                    !chave(&corte)
                        .split_whitespace()
                        .any(|p| p == produtos::normal(s))
                })
                .collect::<Vec<_>>()
                .join(" ");
            i.produto = Some(format!("{corte} de {animal} {extra}").trim().into());
        }
        Base(a, n) => {
            let i = &mut l.compras[a].itens[n];
            match t {
                "tudo" | "total" | "no total" | "pelo item todo" => {
                    i.base = Some(crate::compra::Base::Item)
                }
                "cada" | "por unidade" => i.base = Some(crate::compra::Base::Unidade),
                "o quilo" | "por quilo" | "kg" | "o kg" | "por kg" | "o litro" | "por litro" => {
                    i.base = Some(crate::compra::Base::Medida);
                    i.cotacao = Some(if t.contains("litro") { "L" } else { "kg" }.into())
                }
                _ => return Ok(None),
            }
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
            if texto.contains('?')
                || opcao(texto, true).is_some()
                || t.starts_with("comprei ")
                || t.contains("nao sei")
                || t.contains("peguei")
                || t.contains("vou ")
                || t.contains("nao ")
                || t.contains("vendi")
                || t.contains("amanha")
                || t.contains("ignore ")
                || t.contains(" mas ")
                || t.chars().any(char::is_numeric)
            {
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
                .trim_start_matches("errei, ")
                .strip_prefix("o total foi ")
                .and_then(evidencia::dinheiro)
                && c.itens.len() == 1
                && c.itens[0].subtotal_informado.is_some()
            {
                c.itens[0].subtotal_informado = Some(p)
            } else if let Some((alvo, preco)) = t.split_once(" foi ")
                && alvo.split_whitespace().count() <= 2
                && !alvo.contains("nao")
                && let Some(n) = ordem(alvo)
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
