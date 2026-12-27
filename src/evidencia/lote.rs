use super::*;
use crate::ia::Leitura;
use anyhow::Context;

fn posicoes<'a>(v: &'a [String], parte: &'a [String]) -> impl Iterator<Item = usize> + 'a {
    v.windows(parte.len().max(1))
        .enumerate()
        .filter_map(move |(p, w)| (w == parte).then_some(p))
}

pub fn contem(texto: &str, parte: &str) -> bool {
    posicoes(&tokens(texto), &tokens(parte)).next().is_some()
}

// Aceita a omissão intermediária da loja (M19) só se reconstruir a sequência.
fn localizar(v: &[String], trecho: &str, loja: &[String]) -> Result<std::ops::Range<usize>> {
    let parte = tokens(trecho);
    ensure!(!parte.is_empty());
    let mut pos = posicoes(v, &parte);
    if let Some(p) = pos.next() {
        ensure!(pos.next().is_none());
        return Ok(p..p + parte.len());
    }
    ensure!(!loja.is_empty());
    let mut encontrado = None;
    for p in posicoes(v, loja) {
        if p == 0 || !matches!(v[p - 1].as_str(), "no" | "na" | "em") {
            continue;
        }
        let sem = [&v[..p - 1], &v[p + loja.len()..]].concat();
        for inicio in posicoes(&sem, &parte) {
            let fim = inicio + parte.len();
            if inicio < p - 1 && fim > p - 1 {
                ensure!(encontrado.replace(inicio..fim + loja.len() + 1).is_none());
            }
        }
    }
    encontrado.context("trecho")
}

fn declarar(
    valor: &mut Option<i64>,
    evidencia: &mut Option<String>,
    p: i64,
    trecho: String,
) -> Result<()> {
    ensure!((1..=MAX).contains(&p));
    if let Some(anterior) = valor {
        ensure!(*anterior == p && evidencia.as_ref().is_some_and(|s| contem(s, &trecho)));
    } else {
        *valor = Some(p);
        *evidencia = Some(trecho);
    }
    Ok(())
}

// Associa cada número à sua linha ou a um total independente. A ordem dos
// objetos recebidos não determina a posição das lojas nem dos itens no texto.
pub fn separar(leitura: &mut Leitura, texto: &str, nova: bool) -> Result<()> {
    let v = tokens(texto);
    ensure!(!v.iter().any(|s| matches!(s.as_str(), "-" | "−")));
    let varias = leitura.compras.len() > 1;
    let lojas: Vec<_> = leitura
        .compras
        .iter()
        .map(|c| {
            let s = chave(c.local.as_deref().unwrap_or(""));
            tokens(
                s.strip_prefix("no ")
                    .or_else(|| s.strip_prefix("na "))
                    .unwrap_or(&s),
            )
        })
        .collect();
    let mut marcas = vec![];
    let mut coberto = vec![false; v.len()];
    for (a, loja) in lojas.iter().enumerate() {
        for p in posicoes(&v, loja) {
            marcas.push((p, a));
            coberto[p..p + loja.len()].fill(true);
        }
    }
    marcas.sort_unstable();
    if nova && leitura.compras.iter().all(|c| c.local.is_some()) {
        for (p, w) in v.windows(2).enumerate() {
            if matches!(w[0].as_str(), "no" | "na" | "em") && w[1] != "total" {
                ensure!(marcas.iter().any(|&(pos, _)| pos == p + 1));
            }
        }
    }
    let mut faixas = vec![];
    for (a, c) in leitura.compras.iter().enumerate() {
        for (n, i) in c.itens.iter().enumerate() {
            let faixa = localizar(&v, i.trecho.as_deref().context("trecho")?, &lojas[a])?;
            if nova && varias && c.local.is_some() {
                let mut dentro = marcas.iter().filter(|(p, _)| faixa.contains(p)).peekable();
                if dentro.peek().is_some() {
                    ensure!(dentro.all(|&(_, b)| b == a));
                } else {
                    ensure!(
                        marcas
                            .iter()
                            .rev()
                            .find(|(p, _)| *p < faixa.start)
                            .is_some_and(|&(_, b)| b == a)
                    );
                }
            }
            coberto[faixa.clone()].fill(true);
            faixas.push((faixa, a, n));
        }
    }
    faixas.sort_by_key(|(f, _, _)| f.start);
    ensure!(faixas.windows(2).all(|w| w[0].0.end <= w[1].0.start));
    let mut total_geral = false;
    let mut totais = vec![false; lojas.len()];
    for (n, s) in v.iter().enumerate() {
        if !matches!(s.as_str(), "total" | "subtotal" | "deu") {
            continue;
        }
        let sufixo = n > 0 && v[n - 1] == "no";
        let geral = v.get(n + 1).is_some_and(|s| s == "geral");
        let (inicio, fim, valor) = if sufixo {
            let k = (0..n - 1)
                .rev()
                .take(2)
                .find(|&k| dinheiro(&v[k]).is_some())
                .context("total")?;
            (k, n + 1, k)
        } else {
            let k = (n + 1..v.len())
                .take(6)
                .find(|&k| dinheiro(&v[k]).is_some())
                .context("total")?;
            (n, k + 1, k)
        };
        let p = dinheiro(&v[valor]).context("total")?;
        let (faixa, a, item) = faixas
            .iter()
            .rev()
            .find(|(f, _, _)| f.start <= inicio)
            .context("escopo")?;
        let (a, item) = (*a, *item);
        if faixa.contains(&valor) {
            // "total" dentro do último trecho pode ser da loja inteira.
            // Sem separação inequívoca, não o atribuir a uma linha.
            ensure!(s != "total" && faixa.contains(&n));
            continue;
        }
        coberto[inicio..fim].fill(true);
        let trecho = v[inicio..fim].join(" ");
        if geral || varias && sufixo && s == "total" {
            ensure!(!total_geral);
            total_geral = true;
            declarar(
                &mut leitura.total_conjunto,
                &mut leitura.evidencia_total,
                p,
                trecho,
            )?;
        } else if s == "subtotal" || s == "deu" {
            ensure!(
                leitura.compras[a].itens[item]
                    .subtotal_informado
                    .replace(p)
                    .is_none()
            );
        } else {
            ensure!(!totais[a]);
            totais[a] = true;
            let c = &mut leitura.compras[a];
            declarar(&mut c.total_informado, &mut c.evidencia_total, p, trecho)?;
        }
    }
    ensure!(total_geral || leitura.total_conjunto.is_none());
    for (a, c) in leitura.compras.iter().enumerate() {
        ensure!(totais[a] || c.total_informado.is_none());
    }
    for (n, s) in v.iter().enumerate() {
        if !coberto[n] {
            ensure!(
                !s.starts_with(|c: char| c.is_ascii_digit())
                    && !matches!(
                        s.as_str(),
                        "nao" | "mais" | "cada" | "/" | "remover" | "trocar"
                    )
            );
        }
    }
    Ok(())
}
