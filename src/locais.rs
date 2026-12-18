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
                _ => (),
            }
            if p.chars().count() <= 3 && p == p.to_uppercase() {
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

fn distancia(a: &str, b: &str) -> Option<usize> {
    let a = chave(a);
    let b = chave(b);
    let tamanho = a.chars().count().min(b.chars().count());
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

fn cadastrar(db: &Connection, conta: i64, entrada: &str, nome: &str) -> Result<()> {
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

pub fn importar(db: &mut Connection) -> Result<()> {
    let tx = db.transaction()?;
    {
        let mut stmt=tx.prepare("SELECT id,conta,dados->>'local' FROM compras WHERE id NOT IN (SELECT compra_id FROM compra_local) ORDER BY id")?;
        let mut linhas = stmt.query([])?;
        while let Some(r) = linhas.next()? {
            vincular(&tx, r.get(1)?, r.get(0)?, &r.get::<_, String>(2)?)?;
        }
    }
    tx.commit()?;
    Ok(())
}

fn nomes(db: &Connection, conta: i64) -> Result<Vec<String>> {
    let mut stmt =
        db.prepare("SELECT nome FROM locais WHERE conta=? GROUP BY nome ORDER BY min(rowid)")?;
    Ok(stmt
        .query_map([conta], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?)
}

fn perguntar(a: &str, b: &str, historico: bool) -> String {
    if historico {
        format!(
            "“{a}” e “{b}” são o mesmo lugar? Se sim, vou agrupar as compras como “{b}”. Responda sim ou não."
        )
    } else {
        format!("Você escreveu “{a}”. Quis dizer “{b}”? Responda sim ou não.")
    }
}

fn propor(db: &Connection, conta: i64, a: &str, b: &str, historico: bool) -> Result<String> {
    db.execute(
        "INSERT INTO confirmacoes VALUES(?,?,?,?)",
        params![conta, a, b, historico],
    )?;
    Ok(perguntar(a, b, historico))
}

pub fn conferir(db: &Connection, conta: i64, nome: &mut String) -> Result<Option<String>> {
    if let Some(exato) = db
        .query_row(
            "SELECT nome FROM locais WHERE conta=? AND chave=?",
            (conta, chave(nome)),
            |r| r.get::<_, String>(0),
        )
        .optional()?
    {
        *nome = exato;
        return Ok(None);
    }
    *nome = formatar(nome);
    if let Some((_, outro)) = nomes(db, conta)?
        .into_iter()
        .filter_map(|s| distancia(nome, &s).map(|d| (d, s)))
        .min_by_key(|(d, _)| *d)
    {
        return Ok(Some(propor(db, conta, nome, &outro, false)?));
    }
    Ok(None)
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

pub enum Decisao {
    Livre,
    Resposta(String),
    Continuar(String),
}

pub fn decidir(db: &Connection, conta: i64, texto: &str) -> Result<Decisao> {
    let Some((a, b, historico)) = db
        .query_row(
            "SELECT origem,destino,historico FROM confirmacoes WHERE conta=?",
            [conta],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, bool>(2)?,
                ))
            },
        )
        .optional()?
    else {
        return Ok(Decisao::Livre);
    };
    let opcao = chave(texto);
    let sim = match opcao.trim_end_matches(['.', '!']) {
        "cancelar" | "/cancelar" => {
            db.execute("DELETE FROM confirmacoes WHERE conta=?", [conta])?;
            return Ok(if historico {
                Decisao::Resposta("Revisão cancelada. Nada foi agrupado.".into())
            } else {
                Decisao::Livre
            });
        }
        "sim" | "s" | "isso" | "isso mesmo" | "correto" | "e esse" | "exato" => true,
        "nao" | "n" | "nao e" | "outro" | "e outro" => false,
        _ => return Ok(Decisao::Resposta(perguntar(&a, &b, historico))),
    };
    db.execute("DELETE FROM confirmacoes WHERE conta=?", [conta])?;
    let nome = if sim { &b } else { &a };
    if historico && sim {
        db.execute(
            "UPDATE locais SET nome=? WHERE conta=? AND nome=?",
            params![b, conta, a],
        )?;
    } else {
        cadastrar(db, conta, &a, nome)?;
    }
    if !sim {
        db.execute(
            "INSERT OR IGNORE INTO distintos VALUES(?,?,?)",
            params![conta, a, b],
        )?;
    }
    Ok(if historico {
        let resumo = if sim {
            format!("Agrupei as compras em {b}.")
        } else {
            "Mantive os locais separados.".into()
        };
        Decisao::Resposta(format!("{resumo} Use /revisar para conferir outro par."))
    } else {
        Decisao::Continuar(nome.clone())
    })
}
