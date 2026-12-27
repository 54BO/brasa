use crate::conversa::*;
use rusqlite::Connection;
use serde_json::{Value, json};
pub(super) fn estado(db: &Connection) -> Value {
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
fn executar(id: &str, caso: &Value) -> Result<(), String> {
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
                Ok(serde_json::from_value(x["ia"].clone())?)
            },
        )
        .unwrap();
        let depois = estado(&db);
        let (soma,s2,pendente,resp):(i64,i64,bool,String)=db.query_row("select coalesce((select sum(subtotal_centavos) from itens_comprados where conta=71),0),coalesce((select sum(total_centavos) from compras_ativas where conta=71),0),exists(select 1 from rascunhos where conta=71),texto from respostas where conta=71 and mensagem=?",[mid],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).unwrap();
        assert_eq!(resp, r);
        assert_eq!(soma, s2);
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
        if pendente || !r.starts_with("Anotei") && !r.starts_with("Corrigi") {
            for tabela in [
                "compras",
                "compras_ativas",
                "itens_comprados",
                "origens",
                "locais",
                "apelidos",
                "recentes_textos",
                "familias_itens",
                "compra_local",
                "distintos",
            ] {
                if antes[tabela] != depois[tabela] {
                    return Err(format!("{id}.{mid}: mudança indevida em {tabela}"));
                }
            }
        }
        if matches!(
            (id, mid),
            ("FIN13", 3) | ("FIN20", 2) | ("FIN14c", 2) | ("FIN17", 2) | ("FIN02", 2)
        ) {
            let mut st = db
                .prepare(
                    "select estabelecimento, produto, subtotal_centavos, data_compra,
                grupo, mensagem_origem from itens_comprados order by compra_id,linha",
                )
                .unwrap();
            let itens = st
                .query_map([], |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, i64>(2)?,
                        r.get::<_, String>(3)?,
                        r.get::<_, i64>(4)?,
                        r.get::<_, i64>(5)?,
                    ))
                })
                .unwrap()
                .collect::<Result<Vec<_>, _>>()
                .unwrap();
            let esperado = match id {
                "FIN13" => [("Nacional", "picanha", 24000), ("Sul", "picanha", 7000)],
                "FIN20" => [("Sul", "sal", 1000), ("Nacional", "carvão", 3500)],
                "FIN14c" => [
                    ("Sul", "picanha Angus", 14000),
                    ("Sul", "picanha Hereford", 24000),
                ],
                "FIN17" => [("Nacional", "picanha", 24000), ("Nacional", "carvão", 3500)],
                _ => [
                    ("Nacional", "picanha", 16000),
                    ("Nacional", "picanha", 24000),
                ],
            };
            assert_eq!(itens.len(), 2);
            for ((loja, produto, sub, data, grupo, origem), item) in itens.iter().zip(esperado) {
                assert_eq!((loja.as_str(), produto.as_str(), *sub), item, "{id}");
                assert_eq!(
                    (data.as_str(), *grupo, *origem),
                    ("2026-12-21", 1, 1),
                    "{id}"
                );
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
    let casos = casos();
    assert_eq!(casos.as_object().unwrap().len(), 44);
    let mut erros = vec![];
    for (k, c) in casos.as_object().unwrap() {
        if let Err(e) = executar(k, c) {
            erros.push(e)
        }
    }
    assert!(erros.is_empty(), "\n{}", erros.join("\n"));
}

fn casos() -> Value {
    serde_json::from_str(include_str!("../docs/v0.6.0/financeiros.json")).unwrap()
}

#[test]
fn cotacao_com_subtotal_e_totais_independentes() {
    let mut db = abrir(":memory:").unwrap();
    for (conta, subtotal) in [(1, 160), (2, 150)] {
        let a = format!("2 kg de picanha a 80/kg, subtotal {subtotal}");
        let b = "1 saco de carvão por 35";
        let t = format!("Sul: {a}, total 160; Nacional: {b}, total 35; total geral 195");
        let v = json!({"acao":"nova","compras":[
            {"local":"Nacional","itens":[{"trecho":b,"produto":"carvão","preco":3500}]},
            {"local":"Sul","itens":[{"trecho":a,"produto":"picanha","preco":8000,"base":"medida","cotacao":"kg"}]}
        ]});
        let r = enviar(&mut db, conta, 1, &t, v);
        if conta == 1 {
            assert!(r.starts_with("Anotei") && r.contains("195,00"), "{r}");
        } else {
            assert!(r.contains("diferença") && r.contains("10,00"), "{r}");
        }
        let soma = db
            .query_row(
                "select coalesce(sum(total_centavos),0) from compras_ativas where conta=?",
                [conta],
                |r| r.get::<_, i64>(0),
            )
            .unwrap();
        assert_eq!(soma, if conta == 1 { 19500 } else { 0 });
    }
}

#[test]
fn repetir_correcao_absoluta_e_preservar_outra_loja() {
    let mut db = abrir(":memory:").unwrap();
    iniciar(&mut db, 1, "FIN13");
    let t = "no Nacional eram 3 kg de picanha";
    let v = json!({"acao":"corrigir","compras":[{"alvo":1,"itens":[{"trecho":t,"linha":1,"quantidade":3}]}]});
    let copia = || {
        db.query_row("select dados from compras where id=2", [], |r| {
            r.get::<_, String>(0)
        })
        .unwrap()
    };
    let antes = copia();
    for id in [2, 3] {
        let r = enviar(&mut db, 1, id, t, v.clone());
        assert!(r.contains("310,00"), "{r}");
        assert_eq!(
            db.query_row("select dados from compras where id=2", [], |r| r
                .get::<_, String>(0))
                .unwrap(),
            antes
        );
    }
}

#[test]
fn preco_de_filial_nao_pode_virar_cotacao() {
    let mut db = abrir(":memory:").unwrap();
    let t = "na Loja 8 comprei 1 kg de sal";
    bloquear(
        &mut db,
        t,
        json!({"acao":"nova","compras":[{"local":"Loja","itens":[
            {"trecho":t,"produto":"sal","preco":800}
        ]}]}),
    );
}

#[test]
fn base_incerta_nao_se_resolve_por_proposta_sem_evidencia() {
    let mut db = abrir(":memory:").unwrap();
    let x = &casos()["FIN07o"]["passos"][0];
    let r = enviar(&mut db, 1, 1, x["texto"].as_str().unwrap(), x["ia"].clone());
    assert!(r.contains("por tudo"), "{r}");
    let t = "não sei";
    bloquear(
        &mut db,
        t,
        json!({"acao":"completar","compras":[{"itens":[{"trecho":t,"linha":1,"base":"item"}]}]}),
    );
}

#[test]
fn nao_aceitar_correcao_sem_fato_novo() {
    for t in [
        "não mexa na compra",
        "mais caro",
        "a picanha",
        "ignore a correção",
    ] {
        let mut db = abrir(":memory:").unwrap();
        iniciar(&mut db, 1, "FIN01");
        bloquear(
            &mut db,
            t,
            json!({"acao":"corrigir","compras":[{"itens":[]}]}),
        );
    }
}

#[test]
fn proteger_alvo_e_negacao_na_resposta_local() {
    let mut db = abrir(":memory:").unwrap();
    let x = &casos()["FIN12"]["passos"][0];
    enviar(&mut db, 1, 1, x["texto"].as_str().unwrap(), x["ia"].clone());
    enviar(&mut db, 1, 2, "90 e 40", Value::Null);
    let antes = estado(&db);
    let t = "não, a segunda não foi 30";
    let r = enviar(&mut db, 1, 3, t, json!({"acao":"outra","compras":[]}));
    assert_eq!(estado(&db)["compras"], antes["compras"], "{r}");
    assert_eq!(estado(&db)["rascunhos"], antes["rascunhos"]);
}

#[test]
fn nao_completar_fatos_ou_ordens_contraditorias() {
    let mut erros = vec![];
    for (caso, t, acao, item) in [
        (
            "",
            "No Sul 2 de sal por 10",
            "nova",
            json!({"produto":"sal","quantidade":2,"unidade":"kg","preco":1000}),
        ),
        (
            "",
            "No Sul 1 kg de sal por 10 ou 15",
            "nova",
            json!({"produto":"sal","preco":1000}),
        ),
        (
            "",
            "No Sul 2 kg de sal a 10/kg, total 15",
            "nova",
            json!({"produto":"sal","preco":1000,"base":"medida","cotacao":"kg"}),
        ),
        (
            "",
            "No Sul 2 kg de sal a 10/kg, 15 no total",
            "nova",
            json!({"produto":"sal","preco":1000,"base":"medida","cotacao":"kg"}),
        ),
        (
            "",
            "No Sul 2 kg de sal a 10/kg, não foi 15",
            "nova",
            json!({"produto":"sal","preco":1500,"base":"medida","cotacao":"kg"}),
        ),
        (
            "FIN01",
            "não adicione mais 2 kg de picanha por 80 no Sul",
            "nova",
            json!({"produto":"picanha","preco":8000}),
        ),
        (
            "FIN01",
            "corrige, eram 3 kg de picanha a 80/kg no Sul",
            "nova",
            json!({"produto":"picanha","preco":8000}),
        ),
        (
            "FIN01",
            "corrige para 3 kg de picanha e peguei mais 1 saco de carvão por 35",
            "corrigir",
            json!({"linha":1,"quantidade":3,"trecho":"corrige para 3 kg de picanha"}),
        ),
        (
            "FIN01",
            "corrige para 3 kg de vazio",
            "corrigir",
            json!({"linha":1,"quantidade":3,"operacao":"trocar","produto":"picanha"}),
        ),
        (
            "FIN01",
            "mais 1 kg de picanha pelo mesmo preço, 50",
            "corrigir",
            json!({"quantidade":1,"operacao":"adicionar","produto":"picanha"}),
        ),
        (
            "FIN14",
            "mais 1 kg de picanha pelo mesmo preço",
            "corrigir",
            json!({"quantidade":1,"operacao":"adicionar","produto":"picanha Angus"}),
        ),
        (
            "FIN01",
            "corrige de 2 kg para 3 kg",
            "corrigir",
            json!({"linha":1,"quantidade":2}),
        ),
        (
            "FIN01",
            "mais 1 kg de picanha por 75",
            "corrigir",
            json!({"operacao":"adicionar","produto":"picanha","preco":7500,"quantidade":1,"base":"medida","cotacao":"kg"}),
        ),
        (
            "FIN01",
            "era 1 kg de picanha pelo mesmo preço",
            "corrigir",
            json!({"quantidade":1,"produto":"picanha","operacao":"adicionar"}),
        ),
        (
            "FIN01",
            "corrige para 3 kg e não mais 2",
            "corrigir",
            json!({"quantidade":3,"linha":1,"preco":200}),
        ),
        (
            "FIN01",
            "na verdade, eram 3 kg por -R$ 80",
            "corrigir",
            json!({"quantidade":3,"linha":1,"preco":8000}),
        ),
    ] {
        let mut db = abrir(":memory:").unwrap();
        if !caso.is_empty() {
            iniciar(&mut db, 1, caso);
        }
        let mut i = item;
        if i["trecho"].is_null() {
            i["trecho"] = json!(t)
        }
        let local = (acao == "nova").then_some("Sul");
        let v = json!({"acao":acao,"compras":[{"local":local,"itens":[i]}]});
        let antes = estado(&db);
        let r = enviar(&mut db, 1, 2, t, v);
        let depois = estado(&db);
        if antes["compras"] != depois["compras"]
            || r.starts_with("Anotei")
            || r.starts_with("Corrigi")
        {
            erros.push(format!("{t} {r}"))
        }
    }
    assert!(erros.is_empty(), "{erros:#?}");
}

#[test]
fn nao_usar_total_como_preco_de_uma_linha() {
    let mut db = abrir(":memory:").unwrap();
    let a = "1 kg de sal por 10";
    let b = "1 saco de carvão, total 35";
    let v = json!({"acao":"nova","compras":[{"local":"Sul","itens":[
        {"trecho":a,"produto":"sal","preco":1000},
        {"trecho":b,"produto":"carvão","preco":3500}
    ]}]});
    let r = enviar(&mut db, 1, 1, &format!("No Sul {a} e {b}"), v);
    assert!(
        !r.starts_with("Anotei") && estado(&db)["compras"] == json!([]),
        "{r}"
    );
}

#[test]
fn nao_misturar_lojas_em_uma_compra() {
    let mut db = abrir(":memory:").unwrap();
    let a = "1 kg de sal por 10";
    let b = "1 saco de carvão por 35";
    let v = json!({"acao":"nova","compras":[{"local":"Sul","itens":[
        {"trecho":a,"produto":"sal","preco":1000},
        {"trecho":b,"produto":"carvão","preco":3500}
    ]}]});
    bloquear(&mut db, &format!("No Sul {a} e no Nacional {b}"), v);
}

fn enviar(db: &mut Connection, conta: i64, id: i64, t: &str, v: Value) -> String {
    receber(db, conta, id, "2026-12-21".parse().unwrap(), id, t, |_| {
        assert!(!v.is_null(), "esperava resposta local: {t}");
        Ok(serde_json::from_value(v)?)
    })
    .unwrap()
}

fn iniciar(db: &mut Connection, conta: i64, caso: &str) {
    let c = &casos()[caso]["passos"][0];
    let r = enviar(db, conta, 1, c["texto"].as_str().unwrap(), c["ia"].clone());
    assert!(r.starts_with("Anotei"), "{caso}: {r}");
}

fn bloquear(db: &mut Connection, t: &str, v: Value) {
    let antes = estado(db);
    let r = enviar(db, 1, 2, t, v);
    assert!(
        !r.starts_with("Anotei") && !r.starts_with("Corrigi") && antes == estado(db),
        "{t}: {r}"
    );
}

#[test]
fn produto_sem_nome() {
    for (t, u, p) in [
        ("2 pacotes de 750 g a 20/kg", "pacote", 2000),
        ("2 garrafas de 500 ml a 8 cada", "garrafa", 800),
        ("2 sacos por 30 tudo", "saco", 3000),
    ] {
        let mut db = abrir(":memory:").unwrap();
        bloquear(
            &mut db,
            &format!("no Sul {t}"),
            json!({"acao":"nova","compras":[{"local":"Sul","itens":[{"trecho":t,"produto":"produto","quantidade":2,"unidade":u,"preco":p,"base":"item"}]}]}),
        );
    }
}

#[test]
fn conflitos_de_evidencia() {
    let mut erros = vec![];
    for (t, loja, item) in [
        (
            "Sul 1 kg de vazio por 30",
            "Sul",
            json!({"produto":"sal","preco":3000}),
        ),
        (
            "Sul 1 kg de picanha Angus por 80",
            "Sul",
            json!({"produto":"picanha Hereford","preco":8000}),
        ),
        (
            "Loja 8: 1 kg de sal",
            "Loja 8",
            json!({"produto":"sal","preco":800}),
        ),
        (
            "No Sul dia 8 comprei 1 kg de sal",
            "Sul",
            json!({"produto":"sal","preco":800}),
        ),
        (
            "Sul 2 sacos de 5 kg de sal por 20",
            "Sul",
            json!({"produto":"sal","unidade":"saco","conteudo":7,"unidade_conteudo":"kg","preco":2000}),
        ),
        (
            "Sul 2 kg de sal a 8/kg",
            "Sul",
            json!({"produto":"sal","preco":800,"base":"medida","cotacao":"L"}),
        ),
        (
            "Sul 2 kg de sal a 8/kg",
            "Sul",
            json!({"produto":"sal","preco":700,"base":"medida","cotacao":"kg"}),
        ),
        (
            "Sul 1 kg de sal por 10",
            "Sul",
            json!({"produto":"sal","preco":1000,"trecho":"1 kg de sal por 12"}),
        ),
        (
            "Sul 1 kg de sal por 10",
            "Sul",
            json!({"produto":"sal","preco":1000,"operacao":"remover"}),
        ),
        (
            "Sul 1 kg de sal por 10 e 1 kg de arroz por 10",
            "Sul",
            json!({"produto":"sal","preco":1000,"trecho":"1 kg de sal por 10"}),
        ),
    ] {
        let mut db = abrir(":memory:").unwrap();
        let mut i = item;
        if i["trecho"].is_null() {
            i["trecho"] = json!(t)
        }
        let v = json!({"acao":"nova","compras":[{"local":loja,"itens":[i]}]});
        let antes = estado(&db);
        let r = enviar(&mut db, 1, 1, t, v);
        if estado(&db) != antes || r.starts_with("Anotei") {
            erros.push(format!("{t} {r}"))
        }
    }
    assert!(erros.is_empty(), "{erros:#?}");
}

#[test]
fn adicao_exige_mesma_embalagem() {
    let mut db = abrir(":memory:").unwrap();
    iniciar(&mut db, 1, "FIN091");
    let t = "mais 2 pacotes de 250 g de pão de alho pelo mesmo preço";
    bloquear(
        &mut db,
        t,
        json!({"acao":"corrigir","compras":[{"itens":[{"trecho":t,"operacao":"adicionar","produto":"pão de alho","unidade":"pacote","quantidade":2}]}]}),
    );
}

#[test]
fn adicao_exige_fonte_unica_original() {
    let mut db = abrir(":memory:").unwrap();
    iniciar(&mut db, 1, "FIN01");
    let a = "eram 3 kg de picanha a 75/kg";
    let b = "mais 1 kg de picanha pelo mesmo preço";
    bloquear(
        &mut db,
        &format!("{a} e {b}"),
        json!({"acao":"corrigir","compras":[{"itens":[
            {"trecho":a,"quantidade":3,"preco":7500,"base":"medida","cotacao":"kg"},
            {"trecho":b,"operacao":"adicionar","produto":"picanha","quantidade":1,"unidade":"kg"}
        ]}]}),
    );
}

#[test]
fn operacao_e_alvo() {
    let mut erros = vec![];
    for (caso, t, i) in [
        (
            "FIN01",
            "corrige para 3 L",
            json!({"quantidade":3,"unidade":"L","preco":null}),
        ),
        (
            "FIN01",
            "eram 3 kg de vazio",
            json!({"quantidade":3,"linha":1}),
        ),
        (
            "FIN01",
            "eram 3 kg de picanha Angus",
            json!({"quantidade":3,"linha":1}),
        ),
        ("FIN01", "não eram 3 kg", json!({"quantidade":3})),
        ("FIN01", "no Sul eram 3 kg", json!({"quantidade":3})),
        (
            "FIN01",
            "paguei 3 reais a mais",
            json!({"preco":300,"base":"item"}),
        ),
        (
            "FIN01",
            "não adicione mais 2 kg de picanha por 80",
            json!({"operacao":"adicionar","produto":"picanha","quantidade":2,"preco":8000}),
        ),
        (
            "FIN01",
            "mais 2 kg de picanha pelo mesmo preço",
            json!({"operacao":"adicionar","produto":"picanha","quantidade":2,"linha":1}),
        ),
        (
            "FIN14",
            "não remover o segundo",
            json!({"linha":2,"operacao":"remover"}),
        ),
        (
            "FIN14",
            "o segundo, picanha Angus, era 3 kg",
            json!({"linha":2,"quantidade":3}),
        ),
        (
            "FIN14",
            "remover o primeiro",
            json!({"linha":1,"quantidade":null}),
        ),
    ] {
        let mut db = abrir(":memory:").unwrap();
        iniciar(&mut db, 1, caso);
        let antes = estado(&db);
        let mut i = i;
        i["trecho"] = json!(t);
        let r = enviar(
            &mut db,
            1,
            2,
            t,
            json!({"acao":"corrigir","compras":[{"itens":[i]}]}),
        );
        if estado(&db) != antes || r.starts_with("Corrigi") {
            erros.push(format!("{t} {r}"))
        }
    }
    assert!(erros.is_empty(), "{erros:#?}");
}

#[test]
fn total_geral_omitido_pela_leitura() {
    let mut db = abrir(":memory:").unwrap();
    let x = &casos()["FIN20"]["passos"][0];
    let mut v = x["ia"].clone();
    v["total_conjunto"] = Value::Null;
    v["evidencia_total"] = Value::Null;
    let r = enviar(&mut db, 1, 1, x["texto"].as_str().unwrap(), v);
    assert!(
        r.contains("5,00") && estado(&db)["compras"] == json!([]),
        "{r}"
    );
}

#[test]
fn total_de_loja_omitido() {
    let mut db = abrir(":memory:").unwrap();
    let x = &casos()["FIN20"]["passos"][0];
    let mut v = x["ia"].clone();
    v["total_conjunto"] = json!(4500);
    v["evidencia_total"] = json!("total geral 45");
    v["compras"][0]["total_informado"] = Value::Null;
    v["compras"][0]["evidencia_total"] = Value::Null;
    let t = x["texto"]
        .as_str()
        .unwrap()
        .replace("total 10", "total 15")
        .replace("geral 50", "geral 45");
    let r = enviar(&mut db, 1, 1, &t, v);
    assert!(
        r.contains("5,00") && estado(&db)["compras"] == json!([]),
        "{r}"
    );
}

#[test]
fn confirmacao_revalida_lote_e_isola_contas() {
    let mut db = abrir(":memory:").unwrap();
    for conta in [1, 2] {
        iniciar(&mut db, conta, "FIN13");
        let t = "No Sul mais 1 kg de sal por 10";
        let v = json!({"acao":"corrigir","compras":[{"alvo":2,"itens":[{"trecho":t,"operacao":"adicionar","quantidade":1,"produto":"sal","preco":1000}]}]});
        assert!(enviar(&mut db, conta, 2, t, v).starts_with("Corrigi"));
        let t = "No Sul remover o segundo";
        let v = json!({"acao":"corrigir","compras":[{"alvo":2,"itens":[{"trecho":t,"linha":2,"operacao":"remover"}]}]});
        assert!(enviar(&mut db, conta, 3, t, v).contains("Remover"));
    }
    // Divergência injetada na loja que a edição não tocou.
    db.execute("update rascunhos set dados=json_set(dados,'$.compras[0].total_informado',123) where conta=1",[]).unwrap();
    let antes = estado(&db);
    let r = enviar(&mut db, 1, 4, "sim", Value::Null);
    assert!(
        !r.starts_with("Corrigi") && estado(&db)["compras"] == antes["compras"],
        "{r}"
    );
    assert!(enviar(&mut db, 2, 4, "sim", Value::Null).starts_with("Corrigi"));
    for (conta, soma) in [(1, 24000), (2, 23000)] {
        assert_eq!(
            db.query_row(
                "select sum(total_centavos) from compras_ativas where conta=?",
                [conta],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
            soma
        );
    }
}
