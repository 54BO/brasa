use crate::{compra::*, locais::chave};
use anyhow::{Result, ensure};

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
            || (matches!(c, '-' | '−')
                && a[i + 1..]
                    .iter()
                    .find(|c| !c.is_whitespace())
                    .is_some_and(char::is_ascii_digit))
        {
            out.push(c.to_string())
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
                && chave(texto).contains(&chave(&t))
                && !nums.iter().any(|s| matches!(s.as_str(), "-" | "−"))
                && nums.iter().any(|s| dinheiro(s) == Some(p))
        );
    }
    Ok(())
}
pub fn soma_declarada(texto: &str) -> Option<i64> {
    let v = tokens(texto);
    let n = v.iter().rposition(|s| s == "total")?;
    let valor = |s: &String| dinheiro(s);
    if n > 0 && v[n - 1] == "no" {
        v[..n - 1].iter().rev().take(2).find_map(valor)
    } else {
        v[n + 1..].iter().take(4).find_map(valor)
    }
}
fn extenso(s: &str) -> Option<i64> {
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
pub fn conferir(i: &mut Item, texto: &str, unico: bool, loja: Option<&str>) -> Result<()> {
    let trecho = i.trecho.take().unwrap_or_default();
    let inteiro = chave(texto);
    if !unico {
        let parte = chave(&trecho);
        ensure!(!parte.is_empty());
        if !inteiro.contains(&parte) {
            // Às vezes a extração omite apenas o local no meio do trecho.
            // Aceitar somente se recolocar esse local recuperar a sequência literal.
            let nome = chave(loja.unwrap_or_default());
            ensure!(
                !nome.is_empty()
                    && ["no", "na", "em"].iter().any(|prep| {
                        let alvo = format!(" {prep} {nome} ");
                        inteiro.contains(&alvo) && inteiro.replacen(&alvo, " ", 1).contains(&parte)
                    })
            );
        }
    }
    let t = if unico || trecho.is_empty() {
        texto
    } else {
        &trecho
    };
    let v = tokens(t);
    ensure!(!v.iter().any(|s| s == "-" || s == "−"));
    let palavra = |n: usize| v.get(n).map_or("", String::as_str);
    let tem = |p: &str| v.iter().any(|s| s == p);
    // Uma cotação literal única prevalece mesmo se o extrator calcular o
    // subtotal no campo de preço. Nunca substituir por um número solto.
    if !tem("nao") {
        let mut cotacoes = v.iter().enumerate().filter(|(n, s)| {
            s.starts_with(|c: char| c.is_ascii_digit())
                && matches!(palavra(n + 1), "/" | "o" | "por" | "a")
                && matches!(unidade(palavra(n + 2)).as_str(), "kg" | "g" | "ml" | "L")
        });
        if let Some((_, s)) = cotacoes.next() {
            ensure!(cotacoes.next().is_none());
            i.preco = Some(dinheiro(s).ok_or(anyhow::anyhow!("cotação"))?);
        }
    }
    let mut precos = Vec::new();
    for (n, s) in v.iter().enumerate() {
        let numero = s.starts_with(|c: char| c.is_ascii_digit());
        if numero
            && (n > 0 && matches!(v[n - 1].as_str(), "$" | "paguei" | "por" | "deu")
                || v.get(n + 1)
                    .is_some_and(|s| matches!(s.as_str(), "reais" | "cada" | "pila" | "tudo")))
        {
            precos.push(dinheiro(s).ok_or(anyhow::anyhow!("moeda"))?)
        }
    }
    if let Some(p) = i.preco
        && !precos.is_empty()
    {
        ensure!(precos.iter().all(|x| *x == p))
    }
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
            if ([
                "suin", "vegan", "bovin", "cordeir", "porco", "galinha", "frango", "temperad",
            ]
            .iter()
            .any(|p| w.starts_with(p)))
                && !chave(s).contains(w)
            {
                *s = format!("{s} {w}")
            }
        }
    }
    let mut conteudo = false;
    let mut medidas = vec![];
    for (n, x) in v.iter().enumerate() {
        let u = unidade(palavra(n + 1));
        if !matches!(
            u.as_str(),
            "g" | "kg" | "ml" | "L" | "pacote" | "garrafa" | "saco" | "caixa" | "peça"
        ) {
            continue;
        }
        let Some(q) = decimal(x, 3)
            .or_else(|| extenso(x).map(|v| v * 1000))
            .or(match x.as_str() {
                "meio" | "meia" => Some(500),
                _ => None,
            })
        else {
            ensure!(!x.starts_with(|c: char| c.is_ascii_digit()));
            continue;
        };
        let q = q
            .checked_add(if palavra(n + 2) == "e" && palavra(n + 3) == "meio" {
                500
            } else {
                0
            })
            .ok_or(anyhow::anyhow!("quantidade"))?;
        medidas.push(n);
        if i.unidade.as_ref().is_some_and(|s| {
            matches!(
                unidade(s).as_str(),
                "pacote" | "garrafa" | "saco" | "caixa" | "peça"
            )
        }) && matches!(u.as_str(), "g" | "kg" | "ml" | "L")
        {
            ensure!(!conteudo);
            conteudo = true;
            i.conteudo = Some(Quantidade(q));
            i.medida = Some(u);
        } else {
            ensure!(
                i.quantidade.is_none_or(|a| a.0 == q)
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
        ensure!(
            v.iter()
                .any(|s| decimal(s, 3) == Some(q.0) || extenso(s).is_some_and(|x| x * 1000 == q.0))
        );
    }
    if tem("mesmo") && tem("preco") {
        i.preco = None;
        i.base = None;
        i.cotacao = None;
        return Ok(());
    }
    if i.preco.is_none() {
        let mut opcoes = v
            .iter()
            .enumerate()
            .filter(|(n, _)| {
                !medidas.contains(n)
                    && *n > 0
                    && matches!(palavra(n - 1), "paguei" | "por" | "a" | "$" | "deu")
            })
            .filter_map(|(_, s)| dinheiro(s));
        if let Some(p) = opcoes.next()
            && opcoes.next().is_none()
        {
            i.preco = Some(p)
        }
    }
    let Some(p) = i.preco else { return Ok(()) };
    let n = v
        .iter()
        .enumerate()
        .rfind(|(n, s)| !medidas.contains(n) && dinheiro(s) == Some(p))
        .map(|(n, _)| n)
        .or_else(|| por_extenso(&v, p))
        .ok_or(anyhow::anyhow!("preço"))?;
    let depois = if matches!(palavra(n + 1), "reais" | "pila" | "conto" | "contos") {
        n + 2
    } else {
        n + 1
    };
    let prox = palavra(depois);
    let den = unidade(palavra(depois + 1));
    let por = matches!(prox, "/" | "por" | "o" | "a")
        && matches!(
            den.as_str(),
            "kg" | "g" | "L" | "ml" | "pacote" | "saco" | "garrafa" | "peça" | "caixa" | "unidade"
        );
    let antes = &v[..n];
    let total = tem("tudo") || tem("total") || tem("deu");
    let cada = tem("cada");
    ensure!(!(total && (por || cada)) && (prox != "/" || por));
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
