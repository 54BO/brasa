use super::*;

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
pub(super) fn citado(nome: &str, t: &str) -> bool {
    let texto = format!(" {} ", produtos::normal(t));
    let nome = produtos::normal(nome);
    texto.contains(&format!(" {nome} "))
        || nome
            .split_whitespace()
            .next()
            .is_some_and(|s| s.len() >= 4 && texto.contains(&format!(" {s} ")))
}
fn identificar(itens: &[Item], i: &Item, t: &str) -> Result<usize> {
    if itens.len() == 1 {
        ensure!(ordem(&produtos::normal(t)).is_none_or(|n| n == 0));
        return Ok(0);
    }
    let citado = unico(
        itens
            .iter()
            .enumerate()
            .filter(|(_, x)| x.produto.is_some() && citado(x.nome(), t))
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
    let exato = unico(
        itens
            .iter()
            .enumerate()
            .filter(|(_, x)| t.contains(&chave(x.nome())))
            .map(|(n, _)| n),
    );
    let pos = ordem(t.split(',').next().unwrap_or(t))
        .or_else(|| ordem(t))
        .or(exato)
        .or(citado)
        .or(nome_citado)
        .context(ALVO)?;
    ensure!(exato.is_none_or(|n| n == pos));
    ensure!(pos < itens.len() && nome.is_none_or(|n| n == pos));
    Ok(pos)
}
pub(super) fn aplicar(l: &mut Lote, alteracoes: Vec<Compra>, t: &str) -> Result<Option<String>> {
    let varias = alteracoes.iter().map(|c| c.itens.len()).sum::<usize>() > 1;
    let mut efeitos = vec![];
    // As posições pertencem ao recorte original, inclusive em remoções múltiplas.
    let mut remover = vec![];
    let mut usados = vec![];
    for c in alteracoes {
        let a = if l.compras.len() == 1 {
            0
        } else {
            let loja = unico(
                l.compras
                    .iter()
                    .enumerate()
                    .filter(|(_, x)| x.local.as_ref().is_some_and(|s| t.contains(&chave(s))))
                    .map(|(a, _)| a),
            );
            loja.or_else(|| {
                unico(
                    l.compras
                        .iter()
                        .enumerate()
                        .filter(|(_, x)| {
                            x.local.as_ref().is_some_and(|s| t.contains(&chave(s)))
                                || x.itens
                                    .iter()
                                    .any(|i| i.produto.is_some() && t.contains(&chave(i.nome())))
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
        destino.total_informado = c.total_informado.or(destino.total_informado);
        if let Some(s) = c.local {
            ensure!(destino.local.as_ref().is_none_or(|x| chave(x) == chave(&s)));
            ensure!(t.contains(&chave(&s)) || destino.local.is_some());
            if destino.local.is_none() {
                destino.local = Some(s)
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
            let op = i.operacao.take();
            let parte = i.trecho.take().unwrap_or_default();
            let t = if varias { parte.as_str() } else { t };
            let palavras = evidencia::tokens(t);
            let acrescimo = palavras.windows(2).any(|w| {
                w[0] == "mais"
                    && (decimal(&w[1], 3).is_some()
                        || matches!(w[1].as_str(), "um" | "uma" | "dois" | "duas" | "tres"))
            }) && !t.contains("nao mais")
                || t.contains("adicion")
                || t.contains("acrescent");
            ensure!(matches!(
                op.as_deref(),
                None | Some("editar" | "adicionar" | "remover" | "trocar")
            ));
            ensure!(!acrescimo || op.as_deref() == Some("adicionar"));
            if op.as_deref() == Some("adicionar") {
                ensure!(
                    acrescimo && !t.contains("nao ") && i.quantidade.is_some() && i.linha.is_none()
                );
                if t.contains("mesmo preco") {
                    let mut opcoes = destino.itens.iter().filter(|x| {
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
                            && i.unidade == base.unidade
                    );
                    i.preco = base.preco;
                    i.base = base.base;
                    i.cotacao = base.cotacao.clone();
                    i.produto = base.produto.clone();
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
            let n = match l.pergunta {
                Pergunta::Produto(alvo, n, ..)
                    if alvo == a && i.produto.is_none() && ordem(t).is_none() =>
                {
                    n
                }
                Pergunta::Preco(alvo, n)
                    if alvo == a && i.preco.is_some() && i.produto.is_none() =>
                {
                    n
                }
                _ => identificar(&destino.itens, &i, t)?,
            };
            if matches!(l.pergunta, Pergunta::Preco(..) | Pergunta::Produto(..)) {
                ensure!(
                    ordem(t).is_none_or(|k| k == n)
                        && !destino
                            .itens
                            .iter()
                            .enumerate()
                            .any(|(k, x)| k != n && t.contains(&chave(x.nome())))
                );
            }
            let x = &mut destino.itens[n];
            if let Some(p) = &i.produto
                && op.as_deref() != Some("trocar")
                && x.produto.is_some()
            {
                ensure!(produtos::normal(p) == produtos::normal(x.nome()))
            }
            ensure!(op.as_deref() != Some("trocar") || i.produto.is_some());
            ensure!(i.anterior.is_none_or(|q| {
                Some(q) == x.quantidade
                    && evidencia::tokens(t)
                        .iter()
                        .any(|s| decimal(s, 3) == Some(q.0))
            }));
            ensure!(i.linha.is_none() || i.linha == x.linha);
            ensure!(!usados.contains(&(a, x.linha)));
            usados.push((a, x.linha));
            if op.as_deref() == Some("remover") {
                ensure!(
                    ["remov", "tirar", "tira ", "exclu"]
                        .iter()
                        .any(|w| t.contains(w))
                        && !t.contains("nao")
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
                let dim = |s: &str| match unidade(s).as_str() {
                    "kg" | "g" => 1,
                    "ml" | "L" => 2,
                    _ => 0,
                };
                let anterior = x.unidade.as_deref().unwrap();
                ensure!(
                    unidade(u) == unidade(anterior)
                        || dim(u) != 0 && dim(u) == dim(anterior) && i.quantidade.is_some()
                );
                ensure!(
                    evidencia::tokens(t)
                        .iter()
                        .any(|s| unidade(s) == unidade(u))
                );
            }
            if i.produto.is_some() && produtos::normal(x.nome()) != produtos::normal(i.nome()) {
                if x.produto.is_some() {
                    ensure!(
                        op.as_deref() == Some("trocar")
                            && t.contains("troca")
                            && !t.contains("nao ")
                            && t.contains(&chave(i.nome()))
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
            if i.subtotal_informado.is_some() {
                x.subtotal_informado = i.subtotal_informado;
            }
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

pub(super) fn mover(l: &mut Lote, c: &Compra, t: &str) -> Result<String> {
    let i = &c.itens[0];
    let destino = i.destino.as_deref().context(ALVO)?;
    ensure!(
        !t.contains("nao ")
            && t.contains(&chave(destino))
            && !destino.trim().is_empty()
            && !l.originais.is_empty()
    );
    let a = unico(
        l.compras
            .iter()
            .enumerate()
            .filter(|(_, c)| c.itens.iter().any(|x| citado(x.nome(), t)))
            .map(|(n, _)| n),
    )
    .context(ALVO)?;
    let n = identificar(&l.compras[a].itens, i, t)?;
    let origem = &l.compras[a];
    let local = origem.local.as_deref().context(ALVO)?;
    ensure!(
        chave(destino) != chave(local)
            && i.linha == origem.itens[n].linha
            && c.alvo.is_none_or(|v| v == a + 1)
    );
    let efeito = format!(
        "Mover {} de {local} para {destino} ({})",
        origem.itens[n].nome(),
        reais(origem.itens[n].calculo.as_ref().context(ALVO)?.subtotal)
    );
    let data = origem.data;
    let alvos = l
        .compras
        .iter()
        .enumerate()
        .filter(|(_, c)| c.local.as_deref().map(chave) == Some(chave(destino)))
        .map(|(a, _)| a)
        .collect::<Vec<_>>();
    l.alteradas.push(a);
    if origem.itens.len() == 1 && alvos.is_empty() {
        l.compras[a].local = Some(destino.into());
        return Ok(efeito);
    }
    let b = match alvos.as_slice() {
        [b] if l.compras[*b].data == data => *b,
        [] => {
            l.compras.push(Compra {
                local: Some(destino.into()),
                data,
                ..Default::default()
            });
            l.compras.len() - 1
        }
        _ => anyhow::bail!(ALVO),
    };
    let mut item = l.compras[a].itens.remove(n);
    item.linha = None;
    l.compras[b].itens.push(item);
    l.alteradas.push(b);
    for idx in [a, b] {
        l.compras[idx].total_informado = None;
    }
    if l.compras[a].itens.is_empty() {
        l.compras.remove(a);
        l.origem_movida = Some(a);
        l.alteradas = vec![if b > a { b - 1 } else { b }];
    }
    Ok(efeito)
}
