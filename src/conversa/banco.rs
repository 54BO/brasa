use super::*;

pub fn abrir(caminho: &str) -> Result<Connection> {
    let mut db = Connection::open(caminho)?;
    ensure!(
        db.query_row("pragma user_version", [], |r| r.get::<_, i64>(0))? <= 4,
        "Banco mais recente"
    );
    db.execute_batch("PRAGMA foreign_keys=ON; PRAGMA journal_mode=WAL;")?;
    let tx = db.transaction()?;
    tx.execute_batch(include_str!("../banco.sql"))?;
    locais::importar(&tx)?;
    produtos::iniciar(&tx)?;
    let contas = tx
        .prepare("SELECT conta FROM rascunhos WHERE dados->>'versao' IS NULL")?
        .query_map([], |r| r.get::<_, i64>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    for conta in contas {
        let l = rascunho(&tx, conta)?.context("Rascunho legado ausente")?;
        tx.execute(
            "UPDATE rascunhos SET dados=? WHERE conta=?",
            (serde_json::to_string(&l)?, conta),
        )?;
    }
    {
        let mut stmt = tx.prepare("SELECT conta FROM rascunhos")?;
        for conta in stmt.query_map([], |r| r.get::<_, i64>(0))? {
            rascunho(&tx, conta?)?.context("Pendência inválida")?;
        }
    }
    tx.commit()?;
    Ok(db)
}
pub(super) fn ultima(db: &Connection, conta: i64) -> Result<Lote> {
    let mut l = Lote::default();
    let mut stmt=db.prepare_cached("SELECT id,dados,grupo,total_conjunto,revisao FROM compras_ativas WHERE conta=?1 AND grupo=(SELECT grupo FROM compras_ativas WHERE conta=?1 ORDER BY id DESC LIMIT 1) ORDER BY id")?;
    let mut rows = stmt.query([conta])?;
    while let Some(r) = rows.next()? {
        let mut c: Compra = serde_json::from_str(&r.get::<_, String>(1)?)?;
        if c.versao == 0 {
            for i in &mut c.itens {
                i.calculo = i.calcular();
            }
        }
        l.compras.push(c);
        l.originais.push((r.get(0)?, r.get(4)?));
        l.grupo = r.get(2)?;
        l.total = r.get(3)?;
    }
    l.numerar();
    Ok(l)
}
pub(super) fn rascunho(db: &Connection, conta: i64) -> Result<Option<Lote>> {
    let Some((s, p, id)) = db
        .query_row(
            "SELECT dados,pergunta,alvo FROM rascunhos WHERE conta=?",
            [conta],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, Option<i64>>(2)?,
                ))
            },
        )
        .optional()?
    else {
        return Ok(None);
    };
    let v: Value = serde_json::from_str(&s)?;
    if v["versao"] == 4 {
        let l: Lote = serde_json::from_value(v)?;
        ensure!(!l.compras.is_empty() && l.compras.iter().all(|c| !c.itens.is_empty()));
        use Pergunta::*;
        match &l.pergunta {
            Preco(a, n) | Base(a, n) | Animal(a, n, _) | Produto(a, n, ..) | Nome(a, n) => {
                ensure!(l.compras.get(*a).and_then(|c| c.itens.get(*n)).is_some())
            }
            Loja(a) | Local(a, ..) => ensure!(*a < l.compras.len()),
            _ => (),
        }
        return Ok(Some(l));
    }
    ensure!(v.get("versao").is_none());
    let c: Compra = serde_json::from_value(v)?;
    let mut l = Lote {
        compras: vec![c],
        frase: p,
        versao: 4,
        ..Default::default()
    };
    if let Some(id) = id {
        l.originais.push((id, 0));
        l.alteradas.push(0);
        l.grupo = id
    }
    l.numerar();
    let sugestao=db.query_row(
        "SELECT termo,familia,nome FROM sugestoes_produto JOIN familias ON familia=id WHERE conta=?",
        [conta],|r|Ok((r.get::<_,String>(0)?,r.get::<_,i64>(1)?,r.get::<_,String>(2)?))
    ).optional()?;
    if let Some((a, b)) = confirmacao(db, conta, false)? {
        l.pergunta = Pergunta::Local(0, a, b)
    } else if let Some((t, id, nome)) = sugestao {
        if let Some((n, i)) = l.compras[0]
            .itens
            .iter()
            .enumerate()
            .find(|(_, i)| produtos::normal(i.nome()).starts_with(&t))
        {
            let proposta = match produtos::resolver(db, conta, i.nome())? {
                Produto::Proposta(_, _, s) => s,
                _ => nome,
            };
            l.pergunta = Pergunta::Produto(0, n, t, id, proposta)
        }
    } else {
        for (n, i) in l.compras[0].itens.iter().enumerate() {
            if let Produto::Animal(a) = produtos::resolver(db, conta, i.nome())? {
                l.pergunta = Pergunta::Animal(0, n, a);
                break;
            }
            if i.base == Some(Base::Incerta) {
                l.pergunta = Pergunta::Base(0, n);
                break;
            }
        }
    }
    Ok(Some(l))
}
pub(super) fn confirmacao(
    db: &Connection,
    conta: i64,
    h: bool,
) -> Result<Option<(String, String)>> {
    Ok(db
        .query_row(
            "SELECT origem,destino FROM confirmacoes WHERE conta=? AND historico=?",
            (conta, h),
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?)
}
pub(super) fn limpar(db: &Connection, conta: i64) -> Result<()> {
    for tabela in ["rascunhos", "confirmacoes", "sugestoes_produto"] {
        db.execute(&format!("DELETE FROM {tabela} WHERE conta=?"), [conta])?;
    }
    Ok(())
}
pub(super) fn desfazer(
    db: &Connection,
    conta: i64,
    l: &Lote,
    alvo: Option<usize>,
) -> Result<String> {
    ensure!(ultima(db, conta)?.originais == l.originais);
    let mut r = "Desfiz a compra:".to_string();
    for (n, (id, rev)) in l.originais.iter().enumerate() {
        if alvo.is_some_and(|a| a != n) {
            continue;
        }
        ensure!(db.execute("UPDATE compras SET desfeita_em=CURRENT_TIMESTAMP WHERE conta=? AND id=? AND desfeita_em IS NULL AND EXISTS(SELECT 1 FROM origens WHERE compra_id=? AND revisao=?)",(conta,id,id,rev))?==1);
        r += &format!("\n{}", l.compras[n].resumo());
    }
    db.execute("UPDATE origens SET total_conjunto=NULL WHERE grupo=? AND compra_id IN(SELECT id FROM compras WHERE conta=? AND desfeita_em IS NULL)",(l.grupo,conta))?;
    limpar(db, conta)?;
    Ok(r)
}
pub(super) fn persistir(db: &Connection, conta: i64, l: &mut Lote) -> Result<String> {
    for c in &mut l.compras {
        for i in &mut c.itens {
            i.subtotal_informado = None;
        }
    }
    for (t, id) in &l.termos {
        db.execute(
            "INSERT OR REPLACE INTO apelidos VALUES(?,?,?)",
            params![conta, t, id],
        )?;
    }
    for (x, y, sim) in &l.locais {
        locais::decidir(db, conta, x, y, *sim, false)?;
    }
    let nova = l.originais.is_empty();
    ensure!(nova || l.originais.len() <= l.compras.len() + usize::from(l.origem_movida.is_some()));
    if !nova {
        ensure!(ultima(db, conta)?.originais == l.originais);
    }
    let origem = if !nova {
        db.query_row(
            "SELECT mensagem_origem FROM compras_ativas WHERE conta=? AND id=?",
            (conta, l.originais[0].0),
            |r| r.get::<_, Option<i64>>(0),
        )?
    } else {
        l.mensagem_origem
    };
    if let Some(a) = l.origem_movida.take() {
        ensure!(l.originais.len() == l.compras.len() + 1 && a < l.originais.len());
        let (id, _) = l.originais.remove(a);
        ensure!(db.execute("UPDATE compras SET desfeita_em=CURRENT_TIMESTAMP WHERE conta=? AND id=? AND desfeita_em IS NULL",(conta,id))?==1);
    }
    for (n, c) in l.compras.iter().enumerate() {
        let s = serde_json::to_string(c)?;
        let id = if n >= l.originais.len() {
            db.execute(
                "INSERT INTO compras(conta,dados,total_centavos) VALUES(?,?,?)",
                params![conta, s, c.total()],
            )?;
            let id = db.last_insert_rowid();
            if n == 0 {
                l.grupo = id
            }
            db.execute(
                "INSERT INTO origens(compra_id,grupo,total_conjunto,mensagem_origem) VALUES(?,?,?,?)",
                (id, l.grupo, l.total,origem),
            )?;
            id
        } else {
            let (id, rev) = l.originais[n];
            let alterada = l.alteradas.contains(&n);
            ensure!(
                db.execute(
                    "UPDATE origens SET revisao=revisao+?,total_conjunto=?
                 WHERE compra_id=? AND revisao=? AND EXISTS
                 (SELECT 1 FROM compras WHERE id=? AND conta=? AND desfeita_em IS NULL)",
                    (alterada, l.total, id, rev, id, conta)
                )? == 1
            );
            if !alterada {
                continue;
            }
            ensure!(db.execute("UPDATE compras SET dados=?,total_centavos=? WHERE conta=? AND id=? AND desfeita_em IS NULL",params![s,c.total(),conta,id])?==1);
            id
        };
        locais::vincular(db, conta, id, c.local.as_deref().unwrap())?;
        produtos::vincular(db, conta, id, c)?;
    }
    if nova && !l.assinatura.is_empty() {
        db.execute(
            "DELETE FROM recentes_textos WHERE conta=? AND envio<?",
            (conta, l.envio.saturating_sub(120)),
        )?;
        db.execute(
            "INSERT OR REPLACE INTO recentes_textos VALUES(?,?,?,?)",
            params![conta, l.assinatura, l.envio, l.grupo],
        )?;
    }
    limpar(db, conta)?;
    Ok(format!(
        "{} ✅\n{}",
        if nova { "Anotei" } else { "Corrigi" },
        l.resumo()
    ))
}
