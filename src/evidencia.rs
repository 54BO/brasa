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
    if unico && !trecho.is_empty() && !inteiro.contains(&chave(&trecho)) {
        let mut campos = inteiro.split(',');
        ensure!(
            trecho.contains(',')
                && chave(&trecho)
                    .split(',')
                    .all(|x| campos.any(|c| c.trim() == x.trim()))
        );
    }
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
    let t = if inteiro.contains("nao comprei") {
        inteiro.split_once("so levei").map_or(t, |x| x.1)
    } else {
        t
    };
    let v = tokens(t);
    ensure!(!v.iter().any(|s| s == "-" || s == "−"));
    let palavra = |n: usize| v.get(n).map_or("", String::as_str);
    let tem = |p: &str| v.iter().any(|s| s == p);
    // Uma cotação literal única prevalece mesmo se o extrator calcular o
    // subtotal no campo de preço. Nunca substituir por um número solto.
    let mut subtotal = None;
    let mut prefixo = None;
    let mut indice_cotacao = None;
    for (n, s) in v.iter().enumerate() {
        let antes = if n >= 2 && palavra(n - 1) == "$" && palavra(n - 2) == "r" {
            n - 2
        } else {
            n
        };
        if antes >= 2
            && matches!(palavra(antes - 2), "por" | "/")
            && matches!(
                unidade(palavra(antes - 1)).as_str(),
                "kg" | "g" | "L" | "ml"
            )
            && dinheiro(s).is_some()
        {
            ensure!(
                prefixo.replace(unidade(palavra(antes - 1))).is_none()
                    && i.base != Some(Base::Item)
            );
            ensure!(i.preco.is_none() || i.preco == dinheiro(s));
            indice_cotacao = Some(n);
            i.preco = dinheiro(s);
        }
        if n > 0 && matches!(palavra(n - 1), "deu" | "subtotal" | "total") && dinheiro(s).is_some()
            || palavra(n + 1) == "no" && palavra(n + 2) == "total" && dinheiro(s).is_some()
        {
            ensure!(subtotal.replace(dinheiro(s).unwrap()).is_none());
        }
    }
    {
        let mut cotacoes = v.iter().enumerate().filter(|(n, s)| {
            s.starts_with(|c: char| c.is_ascii_digit())
                && matches!(palavra(n + 1), "/" | "o" | "por" | "a")
                && matches!(unidade(palavra(n + 2)).as_str(), "kg" | "g" | "ml" | "L")
        });
        if let Some((idx, s)) = cotacoes.next() {
            ensure!(indice_cotacao.replace(idx).is_none());
            ensure!(cotacoes.next().is_none());
            let p = dinheiro(s).ok_or(anyhow::anyhow!("cotação"))?;
            if let Some(antigo) = i.preco
                && antigo != p
            {
                let mut copia = i.clone();
                copia.preco = Some(p);
                copia.cotacao = Some(unidade(palavra(idx + 2)));
                copia.base = Some(Base::Medida);
                ensure!(copia.calcular().is_some_and(|c| c.subtotal == antigo));
            }
            i.preco = Some(p);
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
        ensure!(precos.iter().all(|x| *x == p || Some(*x) == subtotal))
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
        if n >= 1 && (palavra(n - 1) == "nao" || n >= 2 && palavra(n - 2) == "nao") {
            continue;
        }
        if i.unidade.as_ref().is_some_and(|s| {
            matches!(
                unidade(s).as_str(),
                "pacote" | "garrafa" | "saco" | "caixa" | "peça"
            )
        }) && matches!(u.as_str(), "g" | "kg" | "ml" | "L")
        {
            ensure!(!conteudo);
            conteudo = true;
            ensure!(
                i.conteudo.is_none_or(|x| x.0 == q)
                    && i.medida.as_ref().is_none_or(|m| unidade(m) == u)
            );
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
        ensure!(v.iter().enumerate().any(|(n, s)| {
            let meio = if palavra(n + 1) == "e" && palavra(n + 2) == "meio" {
                500
            } else {
                0
            };
            (n == 0 || !matches!(palavra(n - 1), "nao" | "/" | "$" | "por" | "filial" | "dia"))
                && (n < 2 || palavra(n - 2) != "nao")
                && !loja.is_some_and(|l| tokens(l).last() == v.get(n))
                && !matches!(palavra(n + 1), "reais" | "pila" | "cada" | "tudo")
                && palavra(n + 1) != "/"
                && (decimal(s, 3).or_else(|| extenso(s).map(|v| v * 1000)) == Some(q.0 - meio))
        }));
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
    let n = indice_cotacao
        .or_else(|| {
            v.iter()
                .enumerate()
                .rfind(|(n, s)| !medidas.contains(n) && dinheiro(s) == Some(p))
                .map(|(n, _)| n)
                .or_else(|| por_extenso(&v, p))
        })
        .ok_or(anyhow::anyhow!("preço"))?;
    ensure!(
        n == 0
            || !matches!(palavra(n - 1), "/" | "nao" | "filial")
                && !loja.is_some_and(|l| tokens(l).last() == v.get(n))
    );
    ensure!(n < 2 || palavra(n - 2) != "nao");
    let depois = if matches!(palavra(n + 1), "reais" | "pila" | "conto" | "contos") {
        n + 2
    } else {
        n + 1
    };
    let prox = palavra(depois);
    // “saco de 10” pode indicar conteúdo. Sem moeda ou base não é preço.
    if n > 0
        && palavra(n - 1) == "de"
        && depois == n + 1
        && !matches!(prox, "cada" | "tudo" | "no" | "/")
        && i.unidade
            .as_deref()
            .is_some_and(|u| matches!(unidade(u).as_str(), "saco" | "pacote" | "caixa" | "garrafa"))
    {
        anyhow::bail!("conteúdo ou preço")
    }

    let den = unidade(palavra(depois + 1));
    let por = matches!(prox, "/" | "por" | "o" | "a")
        && matches!(
            den.as_str(),
            "kg" | "g" | "L" | "ml" | "pacote" | "saco" | "garrafa" | "peça" | "caixa" | "unidade"
        );
    let antes = &v[..n];
    let total = tem("tudo") || tem("total") || tem("deu");
    let cada = tem("cada");
    if por || cada || prefixo.is_some() {
        ensure!(
            !total
                || subtotal.is_some()
                    && v.iter()
                        .enumerate()
                        .any(|(k, s)| k != n && dinheiro(s) == subtotal)
        );
        i.subtotal_informado = subtotal;
    } else {
        ensure!(subtotal.is_none_or(|v| v == p));
    }
    ensure!(prox != "/" || por);
    if let Some(u) = prefixo {
        ensure!(!por && !cada && i.cotacao.as_ref().is_none_or(|s| unidade(s) == u));
        i.cotacao = Some(u);
        i.base = Some(Base::Medida);
        return Ok(());
    }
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

// Quando a loja precede o trecho, conferir a última indicação explícita.
// Para “item no X por ...”, a loja faz parte do próprio trecho.
pub fn vinculo(texto: &str, trecho: &str, loja: &str, nomes: &[String]) -> bool {
    let trecho = chave(trecho);
    let loja = chave(loja);
    if trecho.contains(&loja) {
        return true;
    }
    let Some((antes, _)) = texto.split_once(&trecho) else {
        return true;
    };
    let antes = format!(" {antes}");
    let mut ultima = None;
    for nome in nomes {
        for marca in [
            format!(" no {nome} "),
            format!(" na {nome} "),
            format!(" em {nome} "),
            format!(" {nome}:"),
            format!(" no {nome},"),
            format!(" na {nome},"),
        ] {
            if let Some(pos) = antes.rfind(&marca)
                && ultima.is_none_or(|(p, _)| pos > p)
            {
                ultima = Some((pos, nome));
            }
        }
    }
    ultima.is_none_or(|(_, nome)| nome == &loja)
}
