use crate::conversa::*;
use rusqlite::Connection;
use serde_json::{Value, json};
fn estado(db: &Connection) -> Value {
    let mut v = json!({});
    for tab in [
        "compras",
        "compras_ativas",
        "itens_comprados",
        "rascunhos",
        "confirmacoes",
        "apelidos",
        "locais",
        "distintos",
        "recentes_textos",
        "origens",
        "familias_itens",
        "compra_local",
    ] {
        let mut stmt = db
            .prepare(&format!(
                "SELECT * FROM {tab} {}",
                if tab == "apelidos" {
                    "where conta<>0"
                } else {
                    ""
                }
            ))
            .unwrap();
        let rows = stmt
            .query_map([], |r| {
                Ok((0..r.as_ref().column_count())
                    .map(|n| format!("{:?}", r.get_ref(n).unwrap()))
                    .collect::<Vec<_>>())
            })
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        v[tab] = json!(rows);
    }
    v
}
fn executar(id: &str, caso: &Value, estrito: bool) -> Result<(), String> {
    let mut db = abrir(":memory:").unwrap();
    for x in caso["passos"].as_array().unwrap() {
        let antes = estado(&db);
        let mid = x["id"].as_i64().unwrap();
        let t = x["texto"].as_str().unwrap();
        let mut calls = 0;
        let r = receber(
            &mut db,
            71,
            mid,
            "2026-12-21".parse().unwrap(),
            1797868800 + x["seg"].as_i64().unwrap(),
            t,
            |ctx| {
                calls += 1;
                assert_eq!(ctx["mensagem"], t.trim());
                assert!(!ctx.to_string().contains("calculo"));
                if estrito {
                    crate::ia::validar(crate::contrato::proposta(x), &ctx)
                } else {
                    Ok(serde_json::from_value(x["ia"].clone())?)
                }
            },
        )
        .unwrap();
        let depois = estado(&db);
        let (soma,s2,pendente,resp):(i64,i64,bool,String)=db.query_row("select coalesce((select sum(subtotal_centavos) from itens_comprados where conta=71),0),coalesce((select sum(total_centavos) from compras_ativas where conta=71),0),exists(select 1 from rascunhos where conta=71),texto from respostas where conta=71 and mensagem=?",[mid],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).unwrap();
        assert_eq!(resp, r);
        assert_eq!(soma, s2);
        if std::env::var_os("BRASA_TRACO").is_some() {
            println!(
                "{}",
                json!({"caso":id,"turno":mid,"resposta":r,"saldo":soma,"chamadas":calls,"estado":depois})
            );
        }
        if x["saldo"] != soma
            || x["pendente"] != pendente
            || x["chamadas"] != calls
            || !r
                .to_lowercase()
                .contains(&x["resposta"].as_str().unwrap().to_lowercase())
            || x["leitura"] == true && antes != depois
        {
            return Err(format!(
                "{id}.{mid}: {soma} pend={pendente} IA={calls} {}",
                r.replace('\n', " ")
            ));
        }
        if pendente {
            for tabela in [
                "compras",
                "compras_ativas",
                "itens_comprados",
                "origens",
                "locais",
                "apelidos",
                "recentes_textos",
            ] {
                if antes[tabela] != depois[tabela] {
                    return Err(format!("{id}.{mid}: mudança indevida em {tabela}"));
                }
            }
        }
        if let Some(campos) = x["verificar"].as_object() {
            let mut st = db
                .prepare("select * from itens_comprados where conta=71 order by compra_id,linha")
                .unwrap();
            let mut rows = st.query([]).unwrap();
            let row = rows
                .next()
                .unwrap()
                .ok_or_else(|| format!("{id}.{mid}: faltam linhas"))?;
            for (k, v) in campos {
                if k == "linhas" {
                    continue;
                }
                let val = row.get_ref(k.as_str()).unwrap();
                use rusqlite::types::ValueRef::*;
                let igual = match val {
                    Null => v.is_null(),
                    Integer(n) => v == n,
                    Real(n) => v.as_f64() == Some(n),
                    Text(t) => v == std::str::from_utf8(t).unwrap(),
                    _ => false,
                };
                if !igual {
                    return Err(format!("{id}.{mid}: {k} {val:?} esperado {v}"));
                }
            }
            if let Some(n) = campos.get("linhas")
                && depois["itens_comprados"].as_array().unwrap().len()
                    != n.as_u64().unwrap() as usize
            {
                return Err(format!("{id}.{mid}: linhas"));
            }
        }
        let mut nova = Connection::open_in_memory().unwrap();
        rusqlite::backup::Backup::new(&db, &mut nova)
            .unwrap()
            .step(-1)
            .unwrap();
        db = nova;
        assert_eq!(
            receber(
                &mut db,
                71,
                mid,
                "2026-12-21".parse().unwrap(),
                0,
                t,
                |_| panic!()
            )
            .unwrap(),
            r
        );
        assert_eq!(estado(&db), depois);
    }
    Ok(())
}
#[test]
fn roteiros() {
    let casos: Value = serde_json::from_str(include_str!("../docs/v0.5.0/casos.json")).unwrap();
    let mut erros = vec![];
    for (k, c) in casos.as_object().unwrap() {
        if let Err(e) = executar(k, c, false) {
            erros.push(e)
        }
    }
    assert!(erros.is_empty(), "\n{}", erros.join("\n"));
}
#[test]
fn conversas_com_esquema() {
    let casos: Value = serde_json::from_str(include_str!("../docs/v0.5.0/casos.json")).unwrap();
    let mut erros = Vec::new();
    let mut qtd = 0;
    for (k, c) in casos
        .as_object()
        .unwrap()
        .iter()
        .filter(|(k, _)| k.len() == 3)
    {
        qtd += 1;
        if let Err(e) = executar(k, c, true) {
            erros.push(e)
        }
    }
    assert_eq!(qtd, 100);
    assert!(erros.is_empty(), "{}", erros.join("\n"));
}
