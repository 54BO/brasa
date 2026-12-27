use super::*;

pub(super) fn fora_de_escopo(t: &str, aberto: bool) -> bool {
    let v = evidencia::tokens(t);
    v.starts_with(&["sim".into(), "mas".into()])
        || v.iter().any(|w| {
            matches!(
                w.as_str(),
                "pretendo"
                    | "planejo"
                    | "compraria"
                    | "comprar"
                    | "vendi"
                    | "vender"
                    | "orcamento"
                    | "talvez"
                    | "amanha"
                    | "simule"
                    | "simular"
                    | "vou"
                    | "mover"
                    | "mova"
                    | "transferir"
                    | "transfira"
                    | "realocar"
            ) || aberto
                && matches!(
                    w.as_str(),
                    "comprei" | "peguei" | "levei" | "trouxe" | "mais"
                )
        })
        || v.windows(2).any(|w| {
            matches!(
                (w[0].as_str(), w[1].as_str()),
                ("se", "fosse" | "eu" | "tivesse")
                    | ("acho", "que")
                    | ("nao", "anote" | "registre" | "salve")
            )
        })
}

// Em uma ressalva só admitir a retificação de quantidade na mesma
// linha. A evidência já validou o número; conferir também o resto da oração.
pub(super) fn ressalva_conferida(t: &str, leitura: &Leitura) -> bool {
    let v = evidencia::tokens(t);
    let Some(pos) = v.iter().position(|s| s == "mas") else {
        return true;
    };
    let [c] = leitura.compras.as_slice() else {
        return false;
    };
    let [i] = c.itens.as_slice() else {
        return false;
    };
    let Some(q) = i.quantidade else { return false };
    let cauda = &v[pos + 1..];
    let cauda = if cauda.starts_with(&["na".into(), "verdade".into()]) {
        &cauda[2..]
    } else {
        cauda
    };
    let [verbo, numero, resto @ ..] = cauda else {
        return false;
    };
    if !matches!(verbo.as_str(), "era" | "eram" | "foram")
        || i.operacao.is_some()
        || i.preco.is_none() && i.base.is_none()
    {
        return false;
    }
    match resto {
        [] => decimal(numero, 3) == Some(q.0),
        [u] => {
            i.unidade.as_deref().map(unidade) == Some(unidade(u)) && decimal(numero, 3) == Some(q.0)
        }
        [e, meio] if e == "e" && meio == "meio" => decimal(numero, 3) == q.0.checked_sub(500),
        _ => false,
    }
}

pub(super) fn conflito_em_nova(t: &str) -> bool {
    let v = evidencia::tokens(t);
    t.contains("na verdade")
        || v.iter().enumerate().any(|(n, w)| {
            if w == "tira" {
                // “Assado de tira” e “assado em tira” descrevem o corte.
                return n == 0 || !matches!(v[n - 1].as_str(), "de" | "em");
            }
            if w == "nao" {
                // M13 separa o que foi levado; FIN16 descarta o valor negado.
                // Não transformar uma negação de produto em compra afirmativa.
                return match v.get(n + 1).map(String::as_str) {
                    Some("comprei") => !t.contains("nao comprei"),
                    Some("foi") => v.get(n + 2).and_then(|s| evidencia::dinheiro(s)).is_none(),
                    _ => true,
                };
            }
            matches!(
                w.as_str(),
                "corrige"
                    | "errei"
                    | "retifica"
                    | "remove"
                    | "troca"
                    | "adiciona"
                    | "corrigir"
                    | "corrija"
                    | "remover"
                    | "remova"
                    | "exclua"
                    | "exclui"
                    | "excluir"
                    | "tirar"
                    | "apaga"
                    | "apague"
                    | "apagar"
                    | "cancela"
                    | "cancele"
                    | "cancelar"
                    | "desfaz"
                    | "desfaca"
                    | "desfazer"
                    | "adicione"
                    | "acrescente"
                    | "trocar"
                    | "mais"
            )
        })
}

// Pergunta sobre o ato de anotar, após relato afirmativo de compra.
pub(super) fn pedido_de_anotacao(t: &str) -> bool {
    let Some((relato, pedido)) = t.rsplit_once(',') else {
        return false;
    };
    let relato = relato.strip_prefix("olha so, ").unwrap_or(relato);
    matches!(
        pedido.trim(),
        "anota?" | "pode anotar?" | "consegue anotar?"
    ) && matches!(
        relato.split_whitespace().next(),
        Some("comprei" | "peguei" | "levei")
    ) && !relato.contains('?')
        && !evidencia::tokens(relato).iter().any(|w| {
            matches!(
                w.as_str(),
                "nao"
                    | "ou"
                    | "se"
                    | "sera"
                    | "talvez"
                    | "acho"
                    | "quanto"
                    | "amanha"
                    | "vou"
                    | "simule"
                    | "fingi"
                    | "mas"
            )
        })
}

// Uma pergunta da IA nunca é enviada ao usuário ou usada para autorizar
// escrita. Admitir apenas a lacuna que Rust vai perguntar por conta própria.
pub(super) fn falta_preco(l: &Leitura) -> bool {
    let [c] = l.compras.as_slice() else {
        return false;
    };
    let [i] = c.itens.as_slice() else {
        return false;
    };
    l.acao == Acao::Nova
        && c.local.is_some()
        && i.produto.is_some()
        && i.quantidade.is_some()
        && i.unidade.is_some()
        && i.preco.is_none()
        && c.total_informado.is_none()
        && l.total_conjunto.is_none()
        && matches!(
            chave(l.pergunta.as_deref().unwrap_or("")).trim_end_matches('?'),
            "quanto pagou"
                | "quanto voce pagou"
                | "qual o valor"
                | "qual o preco"
                | "qual foi o preco"
                | "qual foi o valor"
        )
}

// Só um valor sem outro alvo pode herdar a referência da pergunta.
// O preço e a base já passaram por evidencia::conferir no texto integral.
fn so_preco(t: &str, preco: i64) -> bool {
    let s = t
        .strip_prefix("foi ")
        .or_else(|| t.strip_prefix("ficou "))
        .unwrap_or(t);
    let Some((valor, resto)) = respostas::valor_e_unidade(s) else {
        return false;
    };
    valor == preco
        && matches!(
            resto.strip_prefix("reais ").unwrap_or(resto),
            "" | "reais"
                | "o kg"
                | "o quilo"
                | "por kg"
                | "por quilo"
                | "/kg"
                | "o litro"
                | "por litro"
                | "/l"
                | "cada"
                | "por unidade"
                | "no total"
                | "tudo"
        )
}

pub(super) fn resposta_preco(
    db: &Connection,
    conta: i64,
    l: &mut Lote,
    leitura: &mut Leitura,
    t: &str,
) -> Result<Option<(usize, usize)>> {
    if let Pergunta::Base(a, n) = l.pergunta
        && leitura
            .compras
            .iter()
            .flat_map(|c| &c.itens)
            .any(|i| i.preco.is_none() && (i.base.is_some() || i.cotacao.is_some()))
    {
        let [c] = leitura.compras.as_slice() else {
            anyhow::bail!(ALVO)
        };
        let [i] = c.itens.as_slice() else {
            anyhow::bail!(ALVO)
        };
        let (inicio, _) = t.split_once(", mas ").context(ALVO)?;
        let (base, cotacao) = respostas::base_curta(inicio).context(ALVO)?;
        let x = &l.compras[a].itens[n];
        ensure!(
            i.base == Some(base)
                && i.cotacao.as_deref().map(unidade) == cotacao
                && i.operacao.is_none()
                && i.produto.is_none()
                && i.conteudo.is_none()
                && i.unidade.as_deref().map(unidade) == x.unidade
                && c.local.is_none()
                && c.data.is_none()
                && c.total_informado.is_none()
                && leitura.total_conjunto.is_none()
        );
        return Ok(Some((a, n)));
    }
    let Pergunta::Preco(a, n) = l.pergunta else {
        return Ok(None);
    };
    let [c] = leitura.compras.as_mut_slice() else {
        return Ok(None);
    };
    let [i] = c.itens.as_mut_slice() else {
        return Ok(None);
    };
    let Some(preco) = i.preco else {
        return Ok(None);
    };
    if i.operacao.is_some() {
        return Ok(None);
    }
    let (valor, especie) = t
        .rsplit_once(", de ")
        .map_or((t, None), |(v, s)| (v, Some(s)));
    let mut simples = so_preco(valor, preco);
    let varias = l.compras.len() > 1 || l.compras[a].itens.len() > 1;
    let x = &mut l.compras[a].itens[n];
    ensure!(
        x.preco.is_none()
            && c.alvo.is_none_or(|alvo| alvo == a + 1)
            && i.linha.is_none_or(|linha| Some(linha) == x.linha)
    );
    // “Deu 40” como resposta isolada não define a base. A declaração de
    // subtotal na própria compra segue conferida independentemente.
    if x.quantidade != Some(Quantidade(1000))
        && let Some((p, "" | "reais" | "pila")) =
            t.strip_prefix("deu ").and_then(respostas::valor_e_unidade)
    {
        ensure!(p == preco);
        i.base = Some(Base::Incerta);
        i.cotacao = None;
        simples = true;
    }
    if !simples {
        ensure!(especie.is_none());
        if varias || t.contains(" foi ") {
            ensure!(x.produto.is_some() && evidencia::contem(t, x.nome()));
        }
        if !evidencia::contem(t, x.nome()) {
            let inicio = t.split_once(", mas ").map_or(t, |(s, _)| s);
            // Sem produto explícito, nenhum termo alheio ao valor ou à
            // quantidade pode ser atribuído ao item da pergunta.
            let palavras = evidencia::tokens(inicio);
            ensure!(palavras.iter().all(|s| {
                decimal(s, 3).is_some()
                    || evidencia::extenso(s).is_some()
                    || Some(unidade(s)) == x.unidade
                    || matches!(
                        s.as_str(),
                        "foi"
                            | "saiu"
                            | "paguei"
                            | "deu"
                            | "a"
                            | "o"
                            | "por"
                            | "r"
                            | "$"
                            | "reais"
                            | "pila"
                            | "cada"
                            | "no"
                            | "total"
                            | "tudo"
                            | "unidade"
                            | "na"
                            | "verdade"
                            | "eram"
                            | "foram"
                            | "/"
                            | "kg"
                            | "quilo"
                            | "litro"
                            | "l"
                    )
            }));
        }
        return Ok(None);
    }
    ensure!(
        c.data.is_none()
            && c.total_informado.is_none()
            && leitura.total_conjunto.is_none()
            && i.quantidade.is_none()
            && i.conteudo.is_none()
            && i.unidade
                .as_ref()
                .is_none_or(|u| Some(unidade(u)) == x.unidade)
    );
    if let Some(animal) = especie {
        ensure!(matches!(animal, "boi" | "porco" | "frango" | "cordeiro"));
        let Produto::Animal(corte) = produtos::resolver(db, conta, x.nome())? else {
            anyhow::bail!(ALVO)
        };
        let nome = respostas::com_animal(x, &corte, animal);
        let Produto::Certo(canonico, familia) = produtos::resolver(db, conta, &nome)? else {
            anyhow::bail!(ALVO)
        };
        if let Some(p) = &i.produto {
            ensure!(
                produtos::normal(p) == produtos::normal(x.nome())
                    || matches!(produtos::resolver(db,conta,p)?,Produto::Certo(s,id)
                        if id == familia && produtos::normal(&s) == produtos::normal(&canonico))
            );
        }
        x.produto = Some(nome);
        i.produto = None;
    }
    Ok(Some((a, n)))
}
