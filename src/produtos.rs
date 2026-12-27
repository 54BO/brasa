use crate::{compra::Compra, locais::chave};
use anyhow::{Result, ensure};
use rusqlite::{Connection, OptionalExtension, params};

pub fn normal(s: &str) -> String {
    chave(
        &s.trim_matches(|c: char| !c.is_alphanumeric())
            .replace(['-', '‑', '–', '—'], " "),
    )
}

pub fn iniciar(tx: &Connection) -> Result<()> {
    for linha in include_str!("../catalogo.txt")
        .lines()
        .filter(|s| !s.starts_with('#') && !s.is_empty())
    {
        let mut campos = linha.split('|');
        let categoria = campos.next().unwrap();
        let nome = campos.next().unwrap();
        tx.execute(
            "INSERT OR IGNORE INTO familias(nome,categoria) VALUES (?,?)",
            (nome, categoria),
        )?;
        let id: i64 = tx.query_row("SELECT id FROM familias WHERE nome=?", [nome], |r| r.get(0))?;
        for s in std::iter::once(nome).chain(campos) {
            let k = normal(s);
            ensure!(!k.is_empty());
            tx.execute("INSERT OR IGNORE INTO apelidos VALUES (0,?,?)", (&k, id))?;
            ensure!(
                tx.query_row(
                    "SELECT familia=? FROM apelidos WHERE conta=0 AND chave=?",
                    (id, &k),
                    |r| r.get::<_, bool>(0)
                )?,
                "Apelido duplicado: {s}"
            );
        }
    }
    {
        let mut stmt=tx.prepare("SELECT id,conta,dados FROM compras WHERE id NOT IN (SELECT compra_id FROM familias_itens)")?;
        let mut rows = stmt.query([])?;
        while let Some(r) = rows.next()? {
            vincular(
                tx,
                r.get(1)?,
                r.get(0)?,
                &serde_json::from_str(&r.get::<_, String>(2)?)?,
            )?;
        }
    }
    Ok(())
}

pub fn vincular(db: &Connection, conta: i64, id: i64, c: &Compra) -> Result<()> {
    db.execute("DELETE FROM familias_itens WHERE compra_id=?", [id])?;
    for (n, i) in c.itens.iter().enumerate() {
        let familia = match resolver(db, conta, i.nome())? {
            Produto::Certo(_, id) => Some(id),
            _ => None,
        };
        db.execute(
            "INSERT INTO familias_itens VALUES(?,?,?)",
            params![id, n, familia],
        )?;
    }
    Ok(())
}

pub enum Produto {
    Certo(String, i64),
    Proposta(String, i64, String),
    Animal(String),
    Duvida,
    Livre,
}
pub fn nome_exato(db: &Connection, conta: i64, s: &str) -> Result<bool> {
    Ok(s.chars()
        .all(|c| c.is_alphabetic() || matches!(c, ' ' | '-'))
        && matches!(obter(db, conta, &normal(s))?, Some((Some(_), _))))
}
fn obter(db: &Connection, conta: i64, k: &str) -> Result<Option<(Option<i64>, Option<String>)>> {
    Ok(db.prepare_cached("SELECT f.id,f.nome FROM apelidos a LEFT JOIN familias f ON a.familia=f.id WHERE a.conta IN(0,?1) AND a.chave=?2 ORDER BY a.conta DESC LIMIT 1")?
        .query_row((conta,k),|r|Ok((r.get(0)?,r.get(1)?))).optional()?)
}
fn proximo(db: &Connection, k: &str) -> Result<Produto> {
    use Produto::*;
    let unido = k.replace(' ', "");
    let mut stmt=db.prepare_cached("SELECT DISTINCT f.id,f.nome FROM apelidos a JOIN familias f ON f.id=a.familia WHERE conta=0 AND replace(chave,' ','')=?")?;
    let mut rows = stmt.query([&unido])?;
    if let Some(r) = rows.next()? {
        let p = Certo(r.get(1)?, r.get(0)?);
        return Ok(if rows.next()?.is_some() { Duvida } else { p });
    }
    if unido.len() < 4 || unido.chars().any(char::is_numeric) {
        return Ok(Livre);
    }
    let mut stmt=db.prepare_cached("SELECT a.chave,f.id,f.nome FROM apelidos a JOIN familias f ON f.id=a.familia WHERE conta=0 AND abs(length(replace(chave,' ',''))-length(?))<=1")?;
    let mut rows = stmt.query([&unido])?;
    let mut p = Livre;
    while let Some(r) = rows.next()? {
        let chave: String = r.get(0)?;
        if strsim::osa_distance(&chave.replace(' ', ""), &unido) != 1 {
            continue;
        }
        let id = r.get(1)?;
        if matches!(p,Proposta(_,outro,_) if outro!=id) {
            return Ok(Duvida);
        }
        p = Proposta(k.into(), id, r.get(2)?)
    }
    Ok(p)
}
fn compor(nome: &str, extra: &str) -> String {
    let mut s = nome.to_owned();
    for palavra in extra.split_whitespace() {
        let p = match normal(palavra).as_str() {
            "angus" => "Angus",
            "hereford" => "Hereford",
            "braford" => "Braford",
            "wagyu" => "Wagyu",
            "brangus" => "Brangus",
            "nelore" => "Nelore",
            "friboi" => "Friboi",
            _ => palavra,
        };
        if normal(&s).split_whitespace().last() != Some(&normal(p)) {
            s.push(' ');
            s.push_str(p)
        }
    }
    s
}
pub fn resolver(db: &Connection, conta: i64, s: &str) -> Result<Produto> {
    use Produto::*;
    let k = normal(s);
    if let Some((id, nome)) = obter(db, conta, &k)? {
        return Ok(match (id, nome) {
            (Some(id), Some(nome)) => Certo(nome, id),
            _ => Livre,
        });
    }
    let partes: Vec<_> = k.split_whitespace().collect();
    if partes
        .iter()
        .any(|p| p.starts_with("vegan") || p.starts_with("vegetarian"))
    {
        return Ok(Livre);
    }
    if k == "coxao" {
        return Ok(Duvida);
    }
    if let Some(prefixo) = k.trim_end_matches('a').strip_suffix("suin")
        && k.ends_with("aa")
    {
        return Ok(match obter(db, conta, &format!("{prefixo}suina"))? {
            Some((Some(id), Some(nome))) => Proposta(k, id, nome),
            _ => Duvida,
        });
    }
    let p = proximo(db, &k)?;
    if let Proposta(_, id, nome) = &p
        && let Some((inicio, fim)) = k.split_once(' ')
        && let Some((Some(anterior), _)) = obter(db, conta, inicio)?
        && anterior == *id
        && normal(nome).ends_with(&format!(" {fim}"))
    {
        return Ok(Certo(nome.clone(), *id));
    }
    if !matches!(p, Livre) {
        return Ok(p);
    }
    let original = s
        .trim_matches(|c: char| !c.is_alphanumeric())
        .split_whitespace()
        .collect::<Vec<_>>();
    for n in (1..original.len()).rev() {
        for inicio in 0..=original.len() - n {
            let fim = inicio + n;
            let termo = normal(&original[inicio..fim].join(" "));
            let extra = [&original[..inicio], &original[fim..]].concat().join(" ");
            if normal(&extra).split_whitespace().any(|p| {
                matches!(
                    p,
                    "porco"
                        | "boi"
                        | "gado"
                        | "frango"
                        | "galinha"
                        | "peru"
                        | "pato"
                        | "cordeiro"
                        | "ovelha"
                        | "carneiro"
                        | "javali"
                        | "bufalo"
                        | "peixe"
                        | "cabra"
                ) || ["suin", "bovin", "porc", "cordeir", "frang"]
                    .iter()
                    .any(|a| p.starts_with(a))
            }) {
                continue;
            }
            match obter(db, conta, &termo)? {
                Some((Some(id), Some(nome))) => return Ok(Certo(compor(&nome, &extra), id)),
                Some(_) => return Ok(Livre),
                None => (),
            }
        }
    }
    if let Some(corte) = generico(&k).or_else(|| partes.iter().find_map(|s| generico(s))) {
        return Ok(Animal(corte.into()));
    }
    if partes.iter().any(|p| {
        matches!(
            *p,
            "suino" | "suina" | "porco" | "boi" | "frango" | "galinha" | "cordeiro"
        ) || p.starts_with("suin")
    }) {
        return Ok(Livre);
    }
    for (n, p) in original.iter().enumerate() {
        if let Proposta(t, id, nome) = proximo(db, &normal(p))? {
            return Ok(Proposta(
                t,
                id,
                compor(
                    &nome,
                    &[&original[..n], &original[n + 1..]].concat().join(" "),
                ),
            ));
        }
    }
    Ok(Livre)
}

fn generico(s: &str) -> Option<&'static str> {
    Some(match normal(s).as_str() {
        "costela" | "costelas" => "costela",
        "costelao" => "costelão",
        "costelinha" | "costelinhas" => "costelinha",
        "chuleta" | "chuletas" => "chuleta",
        "coracao" | "coracoes" | "coracaozinho" | "coracaozinhos" => "coração",
        "paleta" | "paletas" => "paleta",
        "pernil" | "pernis" => "pernil",
        "lombo" => "lombo",
        "peito" => "peito",
        "figado" => "fígado",
        "bisteca" | "bistecas" => "bisteca",
        "carne moida" | "guizado" | "guisado" => "carne moída",
        _ => return None,
    })
}
