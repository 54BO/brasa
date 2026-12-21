use anyhow::Result;
use rusqlite::{Connection, OptionalExtension, params};
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

pub(crate) fn chave(s: &str) -> String {
    s.to_lowercase()
        .nfd()
        .filter(|c| !is_combining_mark(*c))
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn formatar(s: &str) -> String {
    let s = limpo(s);
    s.split_whitespace()
        .enumerate()
        .map(|(n, p)| {
            let minuscula = p.to_lowercase();
            match minuscula.as_str() {
                "da" | "de" | "do" | "das" | "dos" | "e" if n > 0 => return minuscula,
                "acougue" | "açougue" => return "Açougue".into(),
                "mercadao" | "mercadão" => return "Mercadão".into(),
                "emporio" | "empório" => return "Empório".into(),
                "atacadao" | "atacadão" => return "Atacadão".into(),
                "hortifruti" => return "Hortifruti".into(),
                "bom" => return "Bom".into(),
                "sul" => return "Sul".into(),
                _ => (),
            }
            if (p.chars().count() <= 3 && p == p.to_uppercase())
                || (p.chars().skip(1).any(char::is_uppercase) && p.chars().any(char::is_lowercase))
            {
                return p.to_owned();
            }
            let mut letras = minuscula.chars();
            format!(
                "{}{}",
                letras.next().unwrap().to_uppercase(),
                letras.as_str()
            )
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn limpo(s: &str) -> String {
    let s = s
        .nfc()
        .map(|c| match c {
            '‑' | '–' | '—' => '-',
            c if c as u32 >= 0x1f000 || c == '\u{fe0f}' => ' ',
            _ => c,
        })
        .collect::<String>();
    let mut partes = s
        .trim_matches(|c: char| !c.is_alphanumeric())
        .split_whitespace()
        .collect::<Vec<_>>();
    if partes.len() > 1 && matches!(chave(partes[0]).as_str(), "no" | "na" | "em") {
        partes.remove(0);
    }
    partes.join(" ")
}

fn distancia(a: &str, b: &str) -> Option<usize> {
    let a = chave(&limpo(a));
    let b = chave(&limpo(b));
    let tamanho = a.chars().count().min(b.chars().count());
    if a == b {
        return Some(0);
    }
    if tamanho < 4
        || a.chars()
            .filter(char::is_ascii_digit)
            .ne(b.chars().filter(char::is_ascii_digit))
    {
        return None;
    }
    let d = strsim::damerau_levenshtein(&a, &b);
    (d > 0 && (d == 1 || (d == 2 && tamanho >= 12))).then_some(d)
}

pub fn cadastrar(db: &Connection, conta: i64, entrada: &str, nome: &str) -> Result<()> {
    db.execute(
        "INSERT OR IGNORE INTO locais VALUES(?,?,?)",
        params![conta, chave(entrada), nome],
    )?;
    Ok(())
}

pub fn vincular(db: &Connection, conta: i64, id: i64, local: &str) -> Result<()> {
    cadastrar(db, conta, local, &formatar(local))?;
    db.execute(
        "INSERT OR REPLACE INTO compra_local VALUES(?,?)",
        (id, chave(local)),
    )?;
    Ok(())
}

pub fn importar(tx: &Connection) -> Result<()> {
    {
        let mut stmt=tx.prepare("SELECT id,conta,dados->>'local' FROM compras WHERE id NOT IN (SELECT compra_id FROM compra_local) ORDER BY id")?;
        let mut linhas = stmt.query([])?;
        while let Some(r) = linhas.next()? {
            vincular(tx, r.get(1)?, r.get(0)?, &r.get::<_, String>(2)?)?;
        }
    }
    Ok(())
}

fn nomes(db: &Connection, conta: i64) -> Result<Vec<String>> {
    let mut stmt =
        db.prepare("SELECT nome FROM locais WHERE conta=? GROUP BY nome ORDER BY min(rowid)")?;
    Ok(stmt
        .query_map([conta], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?)
}

pub fn perguntar(a: &str, b: &str, historico: bool) -> String {
    if historico {
        format!(
            "“{a}” e “{b}” são o mesmo lugar? Se sim, vou agrupar as compras como “{b}”. Responda sim ou não."
        )
    } else {
        format!("Você escreveu “{a}”. Quis dizer “{b}”? Responda sim ou não.")
    }
}
pub fn conferir(db: &Connection, conta: i64, s: &mut String) -> Result<Option<String>> {
    *s = formatar(s);
    if let Some(nome) = db
        .query_row(
            "SELECT nome FROM locais WHERE conta=? AND chave=?",
            (conta, chave(s)),
            |r| r.get(0),
        )
        .optional()?
    {
        *s = nome;
        return Ok(None);
    }
    Ok(nomes(db, conta)?
        .into_iter()
        .filter_map(|n| distancia(s, &n).map(|d| (d, n)))
        .min_by_key(|v| v.0)
        .map(|v| v.1))
}
pub fn decidir(
    db: &Connection,
    conta: i64,
    a: &str,
    b: &str,
    sim: bool,
    historico: bool,
) -> Result<()> {
    if historico && sim {
        db.execute(
            "UPDATE locais SET nome=? WHERE conta=? AND nome=?",
            params![b, conta, a],
        )?;
    } else {
        cadastrar(db, conta, a, if sim { b } else { a })?;
    }
    if !sim {
        db.execute(
            "INSERT OR IGNORE INTO distintos VALUES(?,?,?)",
            params![conta, a, b],
        )?;
    }
    Ok(())
}

fn propor(db: &Connection, conta: i64, a: &str, b: &str, historico: bool) -> Result<String> {
    db.execute(
        "INSERT INTO confirmacoes VALUES(?,?,?,?)",
        params![conta, a, b, historico],
    )?;
    Ok(perguntar(a, b, historico))
}

pub fn revisar(db: &Connection, conta: i64) -> Result<String> {
    let lista = nomes(db, conta)?;
    for (i, a) in lista.iter().enumerate() {
        for b in &lista[..i] {
            if distancia(a,b).is_some() && !db.query_row(
                "SELECT EXISTS(SELECT 1 FROM distintos WHERE conta=?1 AND ((a=?2 AND b=?3) OR (a=?3 AND b=?2)))",
                params![conta,a,b],|r|r.get::<_,bool>(0))? {
                return propor(db,conta,a,b,true);
            }
        }
    }
    Ok("Não encontrei outros locais parecidos para revisar.".into())
}
