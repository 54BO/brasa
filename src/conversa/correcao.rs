use super::*;

// O contrato de extração não tem destino. Só aceitar a instrução completa
// com origem e destino literais, sem criar ou encerrar compras.
pub(super) fn mover(l: &mut Lote, pedido: &str, hoje: NaiveDate) -> Option<String> {
    fn sem_artigo(s: &str) -> &str {
        s.strip_prefix("o ")
            .or_else(|| s.strip_prefix("a "))
            .unwrap_or(s)
    }
    let (de, para) = pedido.split_once(" para ")?;
    let (nome, origem) = [" do ", " da ", " de "]
        .iter()
        .find_map(|p| de.rsplit_once(p))?;
    let loja = |s: &str| {
        unico(
            l.compras
                .iter()
                .enumerate()
                .filter(|(_, c)| c.local.as_deref().map(chave).as_deref() == Some(s))
                .map(|(n, _)| n),
        )
    };
    let a = loja(origem)?;
    let b = loja(sem_artigo(para))?;
    let x = &l.compras[a];
    let y = &l.compras[b];
    if a == b
        || x.data != y.data
        || x.itens.len() < 2
        || x.versao != 4
        || y.versao != 4
        || x.total_informado.is_some()
        || y.total_informado.is_some()
    {
        return None;
    }
    let n = unico(
        x.itens
            .iter()
            .enumerate()
            .filter(|(_, i)| chave(i.nome()) == sem_artigo(nome))
            .map(|(n, _)| n),
    )?;
    let efeito = format!(
        "Mover {} de {} para {}",
        x.itens[n].nome(),
        x.local.as_ref()?,
        y.local.as_ref()?
    );
    let soma = x.total() + y.total();
    let mut i = l.compras[a].itens.remove(n);
    i.linha = None;
    l.compras[b].itens.push(i);
    l.alteradas = vec![a, b];
    l.validar(hoje).ok()?;
    (soma == l.compras[a].total() + l.compras[b].total()).then_some(efeito)
}

pub(super) fn ordem(t: &str) -> Option<usize> {
    let palavras = [
        "primeir", "segund", "terceir", "quart", "quint", "sext", "setim", "oitav", "non", "decim",
    ];
    unico(
        palavras
            .iter()
            .enumerate()
            .filter(|(_, p)| {
                t.split_whitespace().any(|w| {
                    w.strip_prefix(*p)
                        .is_some_and(|fim| matches!(fim, "o" | "a"))
                })
            })
            .map(|(n, _)| n),
    )
}
fn identificar(itens: &[Item], i: &Item, t: &str) -> Result<usize> {
    let citado = unico(
        itens
            .iter()
            .enumerate()
            .filter(|(_, x)| x.produto.is_some() && evidencia::contem(t, x.nome()))
            .map(|(n, _)| n),
    );
    let nome = unico(
        itens
            .iter()
            .enumerate()
            .filter(|(_, x)| {
                x.produto.is_some()
                    && i.produto
                        .as_ref()
                        .is_some_and(|s| produtos::normal(s) == produtos::normal(x.nome()))
            })
            .map(|(n, _)| n),
    );
    // A referência do extrator serve para conferir o alvo, nunca para
    // escolher entre duas linhas sem indicação na mensagem.
    let nome_citado =
        nome.filter(|&n| produtos::normal(t).contains(&produtos::normal(itens[n].nome())));
    let alvo = t
        .split_once(", ")
        .filter(|(_, fim)| fim.contains("continua igual"))
        .map_or(t, |(inicio, _)| inicio);
    let pos = ordem(&evidencia::tokens(alvo).join(" "))
        .or(citado)
        .or(nome_citado)
        .or((itens.len() == 1).then_some(0))
        .context(ALVO)?;
    ensure!(pos < itens.len() && nome.is_none_or(|n| n == pos) && citado.is_none_or(|n| n == pos));
    Ok(pos)
}

pub(super) fn ambigua(l: &Lote, alteracoes: &[Compra], t: &str) -> Option<(Item, Vec<String>)> {
    let [c] = alteracoes else { return None };
    let [i] = c.itens.as_slice() else { return None };
    let nome = i.produto.as_ref()?;
    if l.compras.len() < 2
        || c.alvo.is_some()
        || c.local.is_some()
        || c.data.is_some()
        || c.total_informado.is_some()
        || i.linha.is_some()
        || i.operacao.is_some()
        || i.quantidade.is_none()
        || !evidencia::contem(t, nome)
        || ordem(t).is_some()
        || evidencia::tokens(t.strip_prefix("na verdade ").unwrap_or(t))
            .iter()
            .any(|p| {
                matches!(
                    p.as_str(),
                    "no" | "na" | "em" | "mais" | "nao" | "remover" | "trocar"
                )
            })
        || l.compras
            .iter()
            .any(|x| x.local.as_ref().is_some_and(|s| evidencia::contem(t, s)))
    {
        return None;
    }
    let lojas: Vec<_> = l
        .compras
        .iter()
        .filter(|x| {
            x.itens
                .iter()
                .any(|y| produtos::normal(y.nome()) == produtos::normal(nome))
        })
        .filter_map(|x| x.local.clone())
        .collect();
    (lojas.len() > 1).then(|| (i.clone(), lojas))
}

fn conferir_operacao(i: &Item, t: &str) -> Result<()> {
    let op = i.operacao.as_deref();
    let v = evidencia::tokens(t);
    let tem = |p: &str| v.iter().any(|w| w == p);
    let adicionar = v.windows(2).enumerate().any(|(n, w)| {
        w[0] == "mais"
            && (n == 0 || v[n - 1] != "nao")
            && (decimal(&w[1], 3).is_some()
                || matches!(w[1].as_str(), "um" | "uma" | "dois" | "duas" | "tres"))
    }) || v.iter().any(|p| {
        matches!(
            p.as_str(),
            "adiciona"
                | "adicione"
                | "adicionar"
                | "inclui"
                | "inclua"
                | "acrescente"
                | "acrescenta"
        )
    });
    let remover = v.iter().any(|p| {
        matches!(
            p.as_str(),
            "remove" | "remova" | "remover" | "tira" | "tirar" | "exclua" | "excluir"
        )
    });
    ensure!(matches!(
        op,
        None | Some("adicionar" | "trocar" | "remover")
    ));
    ensure!(adicionar == (op == Some("adicionar")) && remover == (op == Some("remover")));
    ensure!(!pediu_troca(&v) || op == Some("trocar"));
    if adicionar {
        ensure!(!tem("nao") && !remover && i.quantidade.is_some() && i.linha.is_none());
    } else {
        ensure!(!tem("mais") || evidencia::contem(t, "nao mais"));
        if tem("nao") {
            ensure!(
                !remover
                    && v.first().is_some_and(|w| w != "nao")
                    && v.windows(2)
                        .any(|w| w[0] == "nao" && (w[1] == "mais" || decimal(&w[1], 3).is_some()))
            );
        }
    }
    Ok(())
}

fn pediu_troca(v: &[String]) -> bool {
    v.iter()
        .any(|p| matches!(p.as_str(), "troca" | "troque" | "trocar"))
}

fn conferir_produto(t: &str, nome: &str) -> Result<()> {
    let v = evidencia::tokens(t);
    let produto = evidencia::tokens(nome);
    for (n, w) in v.iter().enumerate() {
        if evidencia::variante(w) {
            ensure!(produto.contains(w));
        }
        if w == "de"
            && n > 0
            && matches!(
                unidade(&v[n - 1]).as_str(),
                "kg" | "g" | "ml" | "L" | "saco" | "pacote" | "garrafa" | "lata" | "caixa" | "peça"
            )
            && let Some(x) = v.get(n + 1)
            && decimal(x, 3).is_none()
        {
            ensure!(produto.contains(x));
        }
    }
    Ok(())
}

fn mesma_dimensao(a: &str, b: &str) -> bool {
    let (a, b) = (unidade(a), unidade(b));
    a == b
        || matches!(
            (a.as_str(), b.as_str()),
            ("kg", "g") | ("g", "kg") | ("ml", "L") | ("L", "ml")
        )
}

pub(super) fn aplicar(
    l: &mut Lote,
    alteracoes: Vec<Compra>,
    t: &str,
    referencia: Option<(usize, usize)>,
) -> Result<Option<String>> {
    let originais = l.compras.clone();
    let mut remover = vec![];
    let mut efeitos = vec![];
    let mut usados = vec![];
    for c in alteracoes {
        let a = if let Some((a, _)) = referencia {
            a
        } else if originais.len() == 1 {
            0
        } else {
            let loja = unico(
                originais
                    .iter()
                    .enumerate()
                    .filter(|(_, x)| x.local.as_ref().is_some_and(|s| evidencia::contem(t, s)))
                    .map(|(a, _)| a),
            );
            loja.or_else(|| {
                unico(
                    originais
                        .iter()
                        .enumerate()
                        .filter(|(_, x)| {
                            x.itens
                                .iter()
                                .any(|i| i.produto.is_some() && evidencia::contem(t, i.nome()))
                        })
                        .map(|(n, _)| n),
                )
            })
            .context(ALVO)?
        };
        ensure!(c.alvo.is_none_or(|alvo| alvo == a + 1));
        if !l.alteradas.contains(&a) {
            l.alteradas.push(a)
        }
        let destino = &mut l.compras[a];
        ensure!(
            !c.itens.is_empty()
                || c.total_informado.is_some()
                || c.local.is_some() && destino.local.is_none()
                || c.data.is_some() && c.data != destino.data
        );
        destino.total_informado = c.total_informado.or(destino.total_informado);
        if let Some(s) = c.local {
            if let Some(atual) = &destino.local {
                ensure!(chave(atual) == chave(&s));
            } else {
                ensure!(evidencia::contem(t, &s));
                destino.local = Some(s)
            }
        }
        if let Some(loja) = &destino.local {
            let palavras = evidencia::tokens(t);
            for (n, p) in palavras.iter().enumerate() {
                if matches!(p.as_str(), "no" | "na" | "em")
                    && palavras
                        .get(n + 1)
                        .is_some_and(|s| !matches!(s.as_str(), "total" | "verdade" | "vdd"))
                {
                    ensure!(palavras[n + 1..].starts_with(&evidencia::tokens(loja)));
                }
            }
        }
        if c.data.is_some()
            && (t.contains("ontem")
                || t.contains("hoje")
                || t.as_bytes()
                    .windows(3)
                    .any(|w| w[0].is_ascii_digit() && w[1] == b'/' && w[2].is_ascii_digit())
                || t.contains("dia "))
        {
            destino.data = c.data
        }
        for mut i in c.itens {
            let parte = i.trecho.take();
            let t = parte.as_deref().unwrap_or(t);
            conferir_operacao(&i, t)?;
            let op = i.operacao.take();
            if op.as_deref() == Some("adicionar") {
                if evidencia::contem(t, "mesmo preco") {
                    // A leitura não pode escolher sozinha uma variante entre várias.
                    if originais[a].itens.len() > 1 {
                        ensure!(i.produto.as_ref().is_some_and(|p| evidencia::contem(t, p)));
                    }
                    let mut opcoes = originais[a].itens.iter().filter(|x| {
                        i.produto.is_none()
                            || produtos::normal(x.nome()) == produtos::normal(i.nome())
                            || produtos::normal(x.nome())
                                .strip_prefix(&produtos::normal(i.nome()))
                                .is_some_and(|s| s == " file")
                    });
                    let base = opcoes.next().context(ALVO)?;
                    ensure!(
                        opcoes.next().is_none()
                            && matches!(base.base, Some(Base::Unidade | Base::Medida))
                            && base.preco.is_some()
                            && base.produto.is_some()
                            && i.unidade.as_deref().map(unidade) == base.unidade
                            && i.conteudo == base.conteudo
                            && i.medida.as_deref().map(unidade) == base.medida
                    );
                    conferir_produto(t, base.nome())?;
                    ensure!(!usados.contains(&(a, base.linha)));
                    usados.push((a, base.linha));
                    i.preco = base.preco;
                    i.base = base.base;
                    i.cotacao = base.cotacao.clone();
                    i.produto = base.produto.clone();
                } else {
                    ensure!(i.produto.as_ref().is_some_and(|p| evidencia::contem(t, p)));
                }
                i.linha = Some(
                    destino
                        .itens
                        .iter()
                        .filter_map(|i| i.linha)
                        .max()
                        .unwrap_or(0)
                        .checked_add(1)
                        .context(ALVO)?,
                );
                destino.itens.push(i);
                continue;
            }
            let n = match referencia {
                Some((_, n)) => n,
                None => identificar(&originais[a].itens, &i, t)?,
            };
            if let Pergunta::Preco(loja, linha) = l.pergunta
                && i.preco.is_some()
                && op.is_none()
            {
                ensure!((a, n) == (loja, linha));
            }
            let x = destino.itens.get_mut(n).context(ALVO)?;
            if op.as_deref() == Some("trocar") {
                ensure!(x.produto.is_some() && i.produto.is_some());
                let termos = evidencia::tokens(t);
                if produtos::normal(x.nome()) == produtos::normal(i.nome()) {
                    // A leitura histórica de M17 rotula a substituição da
                    // quantidade como troca. Exigir a anterior negada no texto.
                    let anterior = x.quantidade.context(ALVO)?;
                    ensure!(
                        !pediu_troca(&termos)
                            && i.quantidade.is_some()
                            && i.preco.is_none()
                            && termos
                                .windows(2)
                                .any(|w| w[0] == "nao" && decimal(&w[1], 3) == Some(anterior.0))
                    );
                } else {
                    ensure!(pediu_troca(&termos));
                }
            }
            ensure!(
                op.as_deref() == Some("remover")
                    || i.quantidade.is_some()
                    || i.preco.is_some()
                    || i.produto
                        .as_ref()
                        .is_some_and(|p| produtos::normal(p) != produtos::normal(x.nome()))
                    || x.unidade.is_none() && i.unidade.is_some()
            );
            ensure!(i.linha.is_none() || i.linha == x.linha);
            ensure!(!usados.contains(&(a, x.linha)));
            usados.push((a, x.linha));
            if x.produto.is_some()
                && (op.as_deref() != Some("trocar")
                    || i.produto.is_none()
                    || produtos::normal(x.nome()) == produtos::normal(i.nome()))
            {
                conferir_produto(t, x.nome())?;
            }
            if op.as_deref() == Some("remover") {
                ensure!(
                    i.quantidade.is_none()
                        && i.preco.is_none()
                        && i.produto
                            .as_ref()
                            .is_none_or(|p| produtos::normal(x.nome()) == produtos::normal(p))
                );
                efeitos.push(format!(
                    "Remover {} de {}",
                    x.nome(),
                    destino.local.as_deref().unwrap_or("sua compra")
                ));
                remover.push((a, n));
                continue;
            }
            if let Some(u) = &i.unidade
                && x.unidade.as_ref().is_some_and(|v| v != u)
            {
                ensure!(
                    x.unidade.as_ref().is_some_and(|v| mesma_dimensao(v, u))
                        && i.quantidade.is_some()
                );
                ensure!(
                    evidencia::tokens(t)
                        .iter()
                        .any(|s| unidade(s) == unidade(u))
                );
            }
            if i.produto.is_some() && produtos::normal(x.nome()) != produtos::normal(i.nome()) {
                ensure!(evidencia::contem(t, i.nome()));
                if x.produto.is_some() {
                    ensure!(
                        op.as_deref() == Some("trocar") && t.contains("troc") && !t.contains("nao")
                    );
                    efeitos.push(format!("Trocar {} por {}", x.nome(), i.nome()));
                }
                x.produto = i.produto
            }
            if i.unidade.as_ref().is_some_and(|u| {
                x.unidade
                    .as_ref()
                    .is_some_and(|atual| unidade(u) != unidade(atual))
            }) && x.base == Some(Base::Unidade)
                && i.preco.is_none()
            {
                x.cotacao = x.unidade.clone();
                x.base = Some(Base::Medida)
            }
            x.quantidade = i.quantidade.or(x.quantidade);
            x.unidade = i.unidade.or(x.unidade.take());
            x.conteudo = i.conteudo.or(x.conteudo);
            x.medida = i.medida.or(x.medida.take());
            x.subtotal_informado = i.subtotal_informado.or(x.subtotal_informado);
            if i.preco.is_some() {
                x.preco = i.preco
            }
            if i.base.is_some()
                && (i.preco.is_some() || matches!(x.base, None | Some(Base::Incerta)))
            {
                x.base = i.base;
                x.cotacao = i.cotacao
            }
        }
    }
    remover.sort_unstable();
    for (a, n) in remover.into_iter().rev() {
        l.compras[a].itens.remove(n);
    }
    Ok((!efeitos.is_empty()).then(|| efeitos.join("; ")))
}
