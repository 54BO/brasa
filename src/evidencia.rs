use crate::{compra::*, locais::chave};
use anyhow::{Result, ensure};
mod lote;
mod normalizacao;
pub use lote::{contem, separar};
pub use normalizacao::normalizar;
use normalizacao::quantidade_medida;

pub fn tokens(s: &str) -> Vec<String> {
    let s = chave(s).replace(" , ", ",").replace(" . ", ".");
    let a: Vec<_> = s.chars().collect();
    let mut out = Vec::new();
    let mut palavra = String::new();
    let mut numero = false;
    for (i, &c) in a.iter().enumerate() {
        let proximo = a.get(i + 1).is_some_and(char::is_ascii_digit);
        let separador = matches!(c, ',' | '.') && numero && proximo;
        let zero = c == 'o'
            && numero
            && palavra.contains([',', '.'])
            && palavra.split([',', '.']).next_back().unwrap().len() == 1
            && !a.get(i + 1).is_some_and(|c| c.is_alphanumeric());
        let digito = c.is_ascii_digit() || separador || zero;
        if !palavra.is_empty() && (numero != digito || !c.is_alphanumeric() && !separador) {
            out.push(std::mem::take(&mut palavra));
        }
        if digito || c.is_alphabetic() {
            palavra.push(if zero { '0' } else { c })
        } else if c == '/'
            || c == '$'
            || (matches!(c, '-' | '−' | '–' | '—')
                && a[i + 1..]
                    .iter()
                    .find(|c| !c.is_whitespace() && !matches!(c, 'r' | '$'))
                    .is_some_and(char::is_ascii_digit))
        {
            out.push(if matches!(c, '–' | '—') {
                "-".into()
            } else {
                c.to_string()
            })
        }
        numero = digito;
    }
    if !palavra.is_empty() {
        out.push(palavra)
    }
    out
}
pub fn dinheiro(s: &str) -> Option<i64> {
    if s.contains('.') && s.contains(',') {
        let (a, b) = s.split_once(',')?;
        if a.split('.').skip(1).any(|n| n.len() != 3) {
            return None;
        }
        return decimal(&format!("{},{b}", a.replace('.', "")), 2);
    }
    decimal(s, 2)
}
pub fn total(p: Option<i64>, e: &mut Option<String>, texto: &str) -> Result<()> {
    let t = e.take().unwrap_or_default();
    if let Some(p) = p {
        let nums = tokens(&t);
        ensure!(
            (1..=MAX).contains(&p)
                && !t.is_empty()
                && contem(texto, &t)
                && !nums.iter().any(|s| matches!(s.as_str(), "-" | "−"))
                && nums.iter().any(|s| dinheiro(s) == Some(p))
        );
    }
    Ok(())
}
pub(crate) fn extenso(s: &str) -> Option<i64> {
    Some(match s {
        "zero" => 0,
        "um" | "uma" => 1,
        "dois" | "duas" => 2,
        "tres" => 3,
        "quatro" => 4,
        "cinco" => 5,
        "seis" => 6,
        "sete" => 7,
        "oito" => 8,
        "nove" => 9,
        "dez" => 10,
        "onze" => 11,
        "doze" => 12,
        "treze" => 13,
        "quatorze" | "catorze" => 14,
        "quinze" => 15,
        "dezesseis" => 16,
        "dezessete" => 17,
        "dezoito" => 18,
        "dezenove" => 19,
        "vinte" => 20,
        "trinta" => 30,
        "quarenta" => 40,
        "cinquenta" => 50,
        "sessenta" => 60,
        "setenta" => 70,
        "oitenta" => 80,
        "noventa" => 90,
        "cem" => 100,
        _ => return None,
    })
}
fn por_extenso(v: &[String], p: i64) -> Option<usize> {
    for (n, s) in v.iter().enumerate() {
        let Some(mut reais) = extenso(s) else {
            continue;
        };
        let mut fim = n;
        let proximo = |n: usize| {
            if v.get(n + 1).is_some_and(|s| s == "e") {
                v.get(n + 2).and_then(|s| extenso(s))
            } else {
                None
            }
        };
        if reais >= 20
            && let Some(u) = proximo(n).filter(|u| *u < 10)
        {
            reais += u;
            fim += 2
        }
        let centavos = proximo(fim).unwrap_or(0);
        if p == 100 * reais + centavos {
            return Some(fim + if centavos > 0 { 2 } else { 0 });
        }
    }
    None
}
pub fn variante(w: &str) -> bool {
    [
        "suin", "vegan", "bovin", "cordeir", "porco", "galinha", "frango", "temperad", "maturad",
        "angus", "hereford", "braford", "brangus", "wagyu", "nelore", "friboi",
    ]
    .iter()
    .any(|s| w.starts_with(s))
}

fn negado(v: &[String], n: usize) -> bool {
    v[..n]
        .iter()
        .rev()
        .take_while(|s| {
            matches!(
                s.as_str(),
                "foi" | "era" | "eram" | "foram" | "mais" | "r" | "$" | "de" | "por" | "nao"
            )
        })
        .any(|s| s == "nao")
}

fn fisica(u: &str) -> bool {
    matches!(u, "kg" | "g" | "ml" | "L")
}

pub fn conferir(i: &mut Item, texto: &str, unico: bool, loja: Option<&str>) -> Result<()> {
    let trecho = i.trecho.take().unwrap_or_default();
    let inteiro = chave(texto);
    if unico && !trecho.is_empty() && !contem(texto, &trecho) {
        let parte = chave(&trecho);
        let mut campos = inteiro.split(',');
        // M04: campos abreviados, na mesma ordem da anotação original.
        ensure!(
            parte.contains(',')
                && parte
                    .split(',')
                    .all(|x| !x.trim().is_empty() && campos.any(|c| c.trim() == x.trim()))
        );
    }
    let t = if unico || trecho.is_empty() {
        texto
    } else {
        &trecho
    };
    let t = if inteiro.contains("nao comprei") {
        let (_, levou) = inteiro
            .split_once("so levei")
            .ok_or_else(|| anyhow::anyhow!("negação"))?;
        if unico {
            levou
        } else {
            ensure!(contem(levou, t));
            t
        }
    } else {
        t
    };
    let v = tokens(t);
    ensure!(!v.iter().any(|s| s == "-" || s == "−"));
    let palavra = |n: usize| v.get(n).map_or("", String::as_str);
    let tem = |p: &str| v.iter().any(|s| s == p);
    if let Some(s) = &mut i.produto {
        *s = s.split_whitespace().collect::<Vec<_>>().join(" ");
        if chave(s).ends_with(" la") {
            s.truncate(s.rfind(' ').unwrap())
        }
        let mut partes = Vec::new();
        for parte in s.split_whitespace() {
            let k = chave(parte);
            let mut candidatas = v
                .iter()
                .filter(|w| k.len() >= 5 && strsim::osa_distance(w, &k) == 1);
            if !tem(&k)
                && let Some(x) = candidatas.next()
                && candidatas.next().is_none()
            {
                partes.push(x.as_str())
            } else {
                partes.push(parte)
            }
        }
        *s = partes.join(" ");
        for w in &v {
            if variante(w) && !chave(s).contains(w) {
                *s = format!("{s} {w}")
            }
        }
    }
    let nome_loja = tokens(loja.unwrap_or_default());
    let reservado = |n: usize| {
        negado(&v, n)
            || n > 0 && matches!(palavra(n - 1), "/" | "filial" | "dia" | "loja" | "box")
            || palavra(n + 1) == "/" && dinheiro(palavra(n + 2)).is_some()
            || !nome_loja.is_empty()
                && v.windows(nome_loja.len())
                    .enumerate()
                    .any(|(p, w)| w == nome_loja && (p..p + w.len()).contains(&n))
    };
    let mut conteudo = false;
    let mut medidas = vec![];
    for (n, x) in v.iter().enumerate() {
        let u = unidade(palavra(n + 1));
        if !matches!(
            u.as_str(),
            "g" | "kg"
                | "ml"
                | "L"
                | "pacote"
                | "garrafa"
                | "lata"
                | "saco"
                | "caixa"
                | "peça"
                | "unidade"
                | "dúzia"
        ) {
            continue;
        }
        let Some(q) = quantidade_medida(x, &u)
            .or_else(|| extenso(x).map(|v| v * 1000))
            .or(match x.as_str() {
                "meio" | "meia" => Some(500),
                _ => None,
            })
        else {
            ensure!(!x.starts_with(|c: char| c.is_ascii_digit()));
            continue;
        };
        // "3 e meio kg" consome o 3 também: ele não pode virar preço.
        let mut inicio = n;
        let mut q = q;
        if matches!(x.as_str(), "meio" | "meia")
            && n >= 2
            && palavra(n - 1) == "e"
            && let Some(inteira) =
                decimal(palavra(n - 2), 3).or_else(|| extenso(palavra(n - 2)).map(|v| v * 1000))
        {
            ensure!(inteira % 1000 == 0 && !palavra(n - 2).contains(['.', ',']));
            inicio -= 2;
            ensure!(inicio == 0 || !matches!(palavra(inicio - 1), "$" | "por" | "paguei"));
            q = inteira
                .checked_add(500)
                .ok_or(anyhow::anyhow!("quantidade"))?;
        }
        if palavra(n + 2) == "e" && palavra(n + 3) == "meio" {
            ensure!(inicio == n && q % 1000 == 0);
            q = q.checked_add(500).ok_or(anyhow::anyhow!("quantidade"))?;
        }
        ensure!(!reservado(inicio));
        medidas.push(inicio);
        if i.unidade.as_ref().is_some_and(|s| {
            matches!(
                unidade(s).as_str(),
                "pacote" | "garrafa" | "lata" | "saco" | "caixa" | "peça"
            )
        }) && matches!(u.as_str(), "g" | "kg" | "ml" | "L")
        {
            ensure!(
                !conteudo
                    && medidas.len() == 2
                    && i.conteudo.is_none_or(|x| x.0 == q)
                    && i.medida.as_ref().is_none_or(|m| unidade(m) == u)
            );
            conteudo = true;
            i.conteudo = Some(Quantidade(q));
            i.medida = Some(u);
        } else {
            ensure!(
                medidas.len() == 1
                    && i.quantidade.is_none_or(|a| a.0 == q)
                    && i.unidade.as_ref().is_none_or(|s| unidade(s) == u)
            );
            i.quantidade = Some(Quantidade(q));
            i.unidade = Some(u);
        }
    }
    if !conteudo
        && i.conteudo.is_none()
        && i.medida
            .as_ref()
            .is_some_and(|s| i.unidade.as_ref().is_some_and(|u| unidade(s) == unidade(u)))
    {
        i.medida = None
    }
    ensure!(conteudo || i.conteudo.is_none());
    if let Some(q) = i.quantidade
        && medidas.is_empty()
    {
        let n = v
            .iter()
            .enumerate()
            .position(|(n, s)| {
                let meio = if palavra(n + 1) == "e" && palavra(n + 2) == "meio" {
                    500
                } else {
                    0
                };
                !reservado(n)
                    && !(n > 0 && matches!(palavra(n - 1), "$" | "por" | "paguei"))
                    && !matches!(palavra(n + 1), "/" | "reais" | "pila" | "cada" | "tudo")
                    && decimal(s, 3).or_else(|| extenso(s).map(|x| x * 1000))
                        == q.0.checked_sub(meio)
            })
            .ok_or_else(|| anyhow::anyhow!("quantidade"))?;
        medidas.push(n);
    }
    let mut cotacao = None;
    let mut valores = vec![];
    let mut subtotal = None;
    let mut precos = vec![];
    for (n, s) in v.iter().enumerate() {
        if medidas.contains(&n) || reservado(n) || !s.starts_with(|c: char| c.is_ascii_digit()) {
            continue;
        }
        let p = dinheiro(s).ok_or_else(|| anyhow::anyhow!("moeda"))?;
        valores.push(p);
        let antes = if n >= 2 && palavra(n - 1) == "$" && palavra(n - 2) == "r" {
            n - 2
        } else {
            n
        };
        let depois = if matches!(palavra(n + 1), "reais" | "pila" | "conto" | "contos") {
            n + 2
        } else {
            n + 1
        };
        let prox = palavra(depois);
        let den = unidade(palavra(depois + 1));
        let prefixo = antes >= 2
            && matches!(palavra(antes - 2), "por" | "/")
            && fisica(&unidade(palavra(antes - 1)));
        let sufixo = matches!(prox, "/" | "o" | "por" | "a") && fisica(&den);
        if prefixo || sufixo {
            ensure!(!(prefixo && sufixo));
            let u = if prefixo {
                ensure!(i.base != Some(Base::Item));
                unidade(palavra(antes - 1))
            } else {
                den
            };
            ensure!(cotacao.replace((p, u)).is_none());
        } else if antes > 0
            && (matches!(palavra(antes - 1), "subtotal" | "total")
                || palavra(antes - 1) == "deu" && prox != "cada")
            || prox == "no" && palavra(depois + 1) == "total"
            || prox == "total" && depois + 1 == v.len()
        {
            ensure!(subtotal.replace(p).is_none());
        } else if n > 0 && matches!(palavra(n - 1), "$" | "paguei" | "por" | "a")
            || matches!(palavra(n + 1), "reais" | "cada" | "pila" | "tudo")
        {
            precos.push(p);
        }
    }
    // Gíria monetária só no fim de uma expressão de preço literal. Nunca
    // reutilizá-la como quantidade nem combinar com outro valor.
    let cinquenta = tem("cinquentao");
    if cinquenta {
        ensure!(
            i.preco == Some(5000)
                && valores.is_empty()
                && !tem("ou")
                && !tem("cada")
                && !tem("nao")
                && !contem(t, "mesmo preco")
                && chave(t)
                    .trim_end_matches(['!', '.', ','])
                    .ends_with(" por cinquentao")
        );
    }
    if contem(t, "mesmo preco") {
        ensure!(valores.is_empty() && !tem("nao"));
        i.preco = None;
        i.base = None;
        i.cotacao = None;
        return Ok(());
    }
    if let Some((p, u)) = cotacao {
        ensure!(valores.len() == 1 + usize::from(subtotal.is_some()));
        ensure!(!tem("cada") && !tem("tudo") && precos.is_empty());
        ensure!(i.cotacao.as_deref().is_none_or(|x| unidade(x) == u));
        let proposto = i.preco.replace(p);
        i.cotacao = Some(u);
        i.base = Some(Base::Medida);
        // M03, M04, M07 e M23: só tolerar o subtotal no campo preço
        // quando a cotação literal independente o reproduzir exatamente.
        if let Some(outro) = proposto
            && outro != p
        {
            ensure!(i.calcular().is_some_and(|c| c.subtotal == outro));
        }
        if let Some(sub) = subtotal {
            ensure!(i.subtotal_informado.replace(sub).is_none());
        }
        ensure!(!tem("total") || subtotal.is_some());
        return Ok(());
    }
    if i.preco.is_none() {
        i.preco = precos.first().copied().or(subtotal);
    }
    let Some(p) = i.preco else { return Ok(()) };
    ensure!(
        precos.iter().all(|x| *x == p) && valores.iter().all(|x| *x == p || Some(*x) == subtotal)
    );
    let n = v
        .iter()
        .enumerate()
        .rfind(|(n, s)| !medidas.contains(n) && !reservado(*n) && dinheiro(s) == Some(p))
        .map(|(n, _)| n)
        .or_else(|| cinquenta.then(|| v.len() - 1))
        .or_else(|| por_extenso(&v, p))
        .ok_or(anyhow::anyhow!("preço"))?;
    ensure!(!reservado(n) && !medidas.contains(&n));
    let depois = if matches!(palavra(n + 1), "reais" | "pila" | "conto" | "contos") {
        n + 2
    } else {
        n + 1
    };
    let prox = palavra(depois);
    ensure!(
        n == 0
            || palavra(n - 1) != "de"
            || depois != n + 1
            || matches!(prox, "cada" | "tudo" | "no" | "/")
            || i.unidade.as_deref().is_none_or(|u| fisica(&unidade(u)))
    );
    let den = unidade(palavra(depois + 1));
    let por = matches!(prox, "/" | "por" | "o" | "a")
        && matches!(
            den.as_str(),
            "kg" | "g"
                | "L"
                | "ml"
                | "pacote"
                | "saco"
                | "garrafa"
                | "lata"
                | "peça"
                | "caixa"
                | "unidade"
        );
    let antes = &v[..n];
    let cada = tem("cada");
    let total = tem("tudo") || tem("total") || tem("deu") && (!cada || subtotal.is_some());
    if por || cada {
        ensure!(!total || subtotal.is_some() && !precos.is_empty());
        if let Some(sub) = subtotal {
            ensure!(i.subtotal_informado.replace(sub).is_none());
        }
    } else {
        ensure!(subtotal.is_none_or(|v| v == p));
    }
    ensure!(prox != "/" || por);
    ensure!(
        i.cotacao
            .as_deref()
            .is_none_or(|u| por && unidade(u) == den)
    );
    i.cotacao = None;
    if por && matches!(den.as_str(), "kg" | "g" | "L" | "ml") {
        i.cotacao = Some(den);
        i.base = Some(Base::Medida);
    } else if por || cada {
        ensure!(!por || i.unidade.as_ref().is_some_and(|u| unidade(u) == den));
        i.base = Some(Base::Unidade);
    } else if total
        || antes
            .iter()
            .rev()
            .take(3)
            .any(|s| matches!(s.as_str(), "por" | "paguei"))
        || i.quantidade == Some(Quantidade(1000))
    {
        i.base = Some(Base::Item);
    } else {
        i.base = Some(Base::Incerta)
    }
    Ok(())
}
