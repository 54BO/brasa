// Cópias privadas: cada teste abre uma cópia própria de uma base fictícia fechada.
use crate::conversa::{abrir, receber};
use rusqlite::Connection;
use serde_json::Value;

fn saldo(db: &Connection) -> i64 {
    db.query_row(
        "SELECT coalesce(sum(subtotal_centavos),0) FROM itens_comprados",
        [],
        |r| r.get(0),
    )
    .unwrap()
}

#[test]
fn preparar() -> anyhow::Result<()> {
    let mut db = abrir("origem.sqlite")?;
    let turnos: Vec<Value> = serde_json::from_str(include_str!("pendencias.json"))?;
    for t in turnos {
        let conta = t["conta"].as_i64().unwrap();
        let id = t["id"].as_i64().unwrap();
        let resposta = receber(
            &mut db,
            conta,
            id,
            "2026-12-21".parse()?,
            1797868800 + id,
            t["texto"].as_str().unwrap(),
            |_| Ok(serde_json::from_value(t["proposta"].clone())?),
        )?;
        println!("{conta}.{id}: {resposta}");
        assert_eq!(saldo(&db), t["saldo"].as_i64().unwrap());
    }
    Ok(())
}

#[test]
fn retomar() -> anyhow::Result<()> {
    let mut db = abrir("destino.sqlite")?;
    let data = "2026-12-21".parse()?;
    let inicial = saldo(&db);
    assert_eq!(inicial, 23000);
    let escolha: bool = db.query_row(
        "SELECT EXISTS(SELECT 1 FROM rascunhos WHERE conta=2)",
        [],
        |r| r.get(0),
    )?;
    let comando = |db: &mut Connection, conta, id, texto: &str| {
        receber(db, conta, id, data, 1797868800 + id, texto, |_| {
            panic!("comando local invocou IA")
        })
    };
    assert!(comando(&mut db, 1, 2, "/ultima")?.contains("não há"));
    assert!(comando(&mut db, 1, 3, "/cancelar")?.contains("Cancelei"));
    let mut falhas = 0;
    for (id, texto) in [(3, "/ultima"), (4, "/cancelar")] {
        match comando(&mut db, 2, id, texto) {
            Ok(r) if id == 3 => assert!(r.contains("Sul") && r.contains("Norte")),
            Ok(r) if escolha => assert_eq!(r, "Cancelei o rascunho."),
            Ok(r) => assert_eq!(r, "Não há rascunho para cancelar."),
            Err(e) => {
                println!("{texto}: {e}");
                falhas += 1;
            }
        }
        assert_eq!(saldo(&db), inicial);
    }
    assert_eq!(falhas, 0, "comandos após troca de versão");
    Ok(())
}
