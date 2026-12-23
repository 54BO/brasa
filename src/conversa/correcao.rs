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
fn identificar(itens: &[Item], i: &Item, t: &str) -> Result<usize> {
    if itens.len() == 1 {
        return Ok(0);
    }
    let citado = unico(
        itens
            .iter()
            .enumerate()
            .filter(|(_, x)| x.produto.is_some() && t.contains(&chave(x.nome())))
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
    let pos = ordem(t).or(citado).or(nome_citado).context(ALVO)?;
    ensure!(pos < itens.len() && nome.is_none_or(|n| n == pos));
    Ok(pos)
}
pub(super) fn aplicar(l: &mut Lote, alteracoes: Vec<Compra>, t: &str) -> Result<Option<String>> {
    let mut efeitos = vec![];
    let mut usados = vec![];
    for c in alteracoes {
        let a = if l.compras.len() == 1 {
            0
        } else {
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
            .context(ALVO)?
        };
        ensure!(c.alvo.is_none_or(|alvo| alvo == a + 1));
        if !l.alteradas.contains(&a) {
            l.alteradas.push(a)
        }
        let destino = &mut l.compras[a];
        destino.total_informado = c.total_informado.or(destino.total_informado);
        if let Some(s) = c.local
            && t.contains(&chave(&s))
        {
            destino.local = Some(s)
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
            if op.as_deref() == Some("adicionar") || t.split_whitespace().any(|w| w == "mais") {
                ensure!(t.contains("mais") || t.contains("adicion") || t.contains("tambem"));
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
                Pergunta::Preco(alvo, n)
                    if alvo == a && i.preco.is_some() && i.produto.is_none() =>
                {
                    n
                }
                _ => identificar(&destino.itens, &i, t)?,
            };
            let x = &mut destino.itens[n];
            ensure!(i.linha.is_none() || i.linha == x.linha);
            ensure!(!usados.contains(&(a, x.linha)));
            usados.push((a, x.linha));
            if op.as_deref() == Some("remover") {
                efeitos.push(format!(
                    "Remover {} de {}",
                    x.nome(),
                    destino.local.as_deref().unwrap_or("sua compra")
                ));
                destino.itens.remove(n);
                continue;
            }
            if let Some(u) = &i.unidade
                && x.unidade.as_ref().is_some_and(|v| v != u)
            {
                ensure!(
                    evidencia::tokens(t)
                        .iter()
                        .any(|s| unidade(s) == unidade(u))
                );
            }
            if i.produto.is_some() && produtos::normal(x.nome()) != produtos::normal(i.nome()) {
                if x.produto.is_some() {
                    ensure!(op.as_deref() == Some("trocar"));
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
    Ok((!efeitos.is_empty()).then(|| efeitos.join("; ")))
}
