use crate::{compra::Compra, locais::chave};
use anyhow::{Result, ensure};
use rusqlite::{Connection, OptionalExtension, params};

fn normal(s: &str) -> String {
    chave(&s.replace(['-', '‑', '–'], " "))
}

pub fn iniciar(db: &mut Connection) -> Result<()> {
    let tx = db.transaction()?;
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
                &tx,
                r.get(1)?,
                r.get(0)?,
                &serde_json::from_str(&r.get::<_, String>(2)?)?,
            )?;
        }
    }
    tx.commit()?;
    Ok(())
}

struct Produto {
    id: Option<i64>,
    descricao: String,
}

fn buscar(db: &Connection, conta: i64, descricao: &str) -> Result<Option<Produto>> {
    let k = normal(descricao);
    let partes: Vec<_> = k.split_whitespace().collect();
    // O termo mais específico tem precedência: picanha suína antes de picanha.
    let mut stmt = db.prepare_cached(
        "SELECT f.id,f.nome FROM apelidos a LEFT JOIN familias f ON f.id=a.familia
        WHERE a.conta IN (0,?1) AND a.chave=?2 ORDER BY a.conta DESC LIMIT 1",
    )?;
    for n in (1..=partes.len()).rev() {
        let termo = partes[..n].join(" ");
        let Some((id, nome)) = stmt
            .query_row((conta, termo), |r| {
                Ok((r.get::<_, Option<i64>>(0)?, r.get::<_, Option<String>>(1)?))
            })
            .optional()?
        else {
            continue;
        };
        let Some(nome) = nome else {
            return Ok(Some(Produto {
                id: None,
                descricao: descricao.to_owned(),
            }));
        };
        return Ok(compor(descricao, &partes, n, nome).map(|descricao| Produto { id, descricao }));
    }
    Ok(None)
}

// A sugestão e o registro devem reconstruir exatamente a mesma descrição.
fn compor(descricao: &str, partes: &[&str], n: usize, mut nome: String) -> Option<String> {
    if n < partes.len() {
        if partes[n..].iter().any(|p| {
            matches!(
                *p,
                "porco"
                    | "suino"
                    | "suina"
                    | "cordeiro"
                    | "carneiro"
                    | "ovelha"
                    | "frango"
                    | "galinha"
                    | "boi"
                    | "bovino"
                    | "bovina"
                    | "peixe"
                    | "bufalo"
                    | "peru"
                    | "pato"
                    | "javali"
                    | "cabra"
            )
        }) {
            return None;
        }
        // Manter a grafia da marca e do preparo, inclusive hífens.
        let separador = |c: char| c.is_whitespace() || matches!(c, '-' | '‑' | '–');
        let mut sufixo = descricao;
        for _ in 0..n {
            let (_, resto) = sufixo.trim_start_matches(separador).split_once(separador)?;
            sufixo = resto;
        }
        nome.push(' ');
        let complemento = sufixo.trim_start_matches(separador);
        for (i, palavra) in complemento.split_whitespace().enumerate() {
            if i > 0 {
                nome.push(' ')
            }
            let grafia = match palavra.to_lowercase().as_str() {
                "angus" => "Angus",
                "wagyu" => "Wagyu",
                "hereford" => "Hereford",
                "brangus" => "Brangus",
                "nelore" => "Nelore",
                "braford" => "Braford",
                _ => palavra,
            };
            nome.push_str(grafia);
        }
    }
    (nome.chars().count() <= 70).then_some(nome)
}

pub fn vincular(db: &Connection, conta: i64, id: i64, c: &Compra) -> Result<()> {
    db.execute("DELETE FROM familias_itens WHERE compra_id=?", [id])?;
    for (n, i) in c.itens.iter().enumerate() {
        let familia =
            buscar(db, conta, i.produto.as_deref().unwrap_or_default())?.and_then(|p| p.id);
        db.execute(
            "INSERT INTO familias_itens VALUES(?,?,?)",
            params![id, n, familia],
        )?;
    }
    Ok(())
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

fn candidato(db: &Connection, k: &str) -> Result<Option<(i64, String)>> {
    if k.chars().count() < 5 || k.chars().any(char::is_numeric) {
        return Ok(None);
    }
    let mut stmt=db.prepare_cached("SELECT a.chave,f.id,f.nome FROM apelidos a JOIN familias f ON a.familia=f.id WHERE a.conta=0 AND abs(length(a.chave)-length(?))<=1")?;
    let mut rows = stmt.query([k])?;
    let mut candidato = None;
    while let Some(r) = rows.next()? {
        let s: String = r.get(0)?;
        if s.split_whitespace().count() == k.split_whitespace().count()
            && strsim::osa_distance(&s, k) == 1
        {
            let id = r.get(1)?;
            if candidato
                .as_ref()
                .is_some_and(|(anterior, _)| *anterior != id)
            {
                return Ok(None);
            }
            candidato = Some((id, r.get(2)?));
        }
    }
    Ok(candidato)
}

fn sugestao(db: &Connection, descricao: &str) -> Result<Option<(String, i64, String)>> {
    let k = normal(descricao);
    let partes: Vec<_> = k.split_whitespace().collect();
    for n in (1..=partes.len()).rev() {
        let termo = partes[..n].join(" ");
        if let Some((id, nome)) = candidato(db, &termo)? {
            return Ok(compor(descricao, &partes, n, nome).map(|proposta| (termo, id, proposta)));
        }
    }
    Ok(None)
}

pub fn conferir(
    db: &Connection,
    conta: i64,
    c: &mut Compra,
    completa: bool,
) -> Result<Option<String>> {
    for item in &mut c.itens {
        let Some(s) = item.produto.as_mut() else {
            continue;
        };
        if let Some(corte) = generico(s) {
            if completa {
                return Ok(Some(format!("Você comprou {corte} de qual animal?")));
            }
        } else if let Some(produto) = buscar(db, conta, s)? {
            *s = produto.descricao;
        } else if completa && let Some((termo, id, nome)) = sugestao(db, s)? {
            db.execute(
                "INSERT INTO sugestoes_produto VALUES(?,?,?)",
                params![conta, termo, id],
            )?;
            return Ok(Some(format!(
                "Você escreveu “{s}”. Quis dizer “{nome}”? Responda sim ou não."
            )));
        }
    }
    Ok(None)
}

pub enum Resposta {
    Livre,
    Repetir,
    Continuar(Compra),
}

pub fn responder(
    db: &Connection,
    conta: i64,
    texto: &str,
    dados: &str,
    pergunta: &str,
) -> Result<Resposta> {
    let mut c: Compra = serde_json::from_str(dados)?;
    let t = normal(texto);
    let t = t.trim_end_matches(['.', '!']);
    if let Some((termo, id)) = db
        .query_row(
            "SELECT termo,familia FROM sugestoes_produto WHERE conta=?",
            [conta],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)),
        )
        .optional()?
    {
        let familia = match t {
            "sim" | "s" | "isso" | "isso mesmo" | "correto" | "exato" => Some(id),
            "nao" | "n" | "outro" | "e outro" => None,
            "cancelar" | "/cancelar" => {
                db.execute("DELETE FROM sugestoes_produto WHERE conta=?", [conta])?;
                return Ok(Resposta::Livre);
            }
            _ => return Ok(Resposta::Repetir),
        };
        db.execute(
            "INSERT OR REPLACE INTO apelidos VALUES(?,?,?)",
            params![conta, normal(&termo), familia],
        )?;
        db.execute("DELETE FROM sugestoes_produto WHERE conta=?", [conta])?;
        return Ok(Resposta::Continuar(c));
    }
    if pergunta.ends_with("de qual animal?") {
        let especie = match t.strip_prefix("de ").unwrap_or(t) {
            "boi" | "gado" | "vaca" | "res" | "bovino" | "bovina" => "boi",
            "porco" | "suina" | "suino" => "porco",
            "frango" | "galinha" | "galeto" => "frango",
            "cordeiro" | "ovelha" | "carneiro" | "peru" | "pato" => {
                t.strip_prefix("de ").unwrap_or(t)
            }
            _ => return Ok(Resposta::Livre),
        };
        for item in &mut c.itens {
            if let Some(corte) = item.produto.as_deref().and_then(generico) {
                item.produto = Some(format!("{corte} de {especie}"));
                return Ok(Resposta::Continuar(c));
            }
        }
    }
    Ok(Resposta::Livre)
}
