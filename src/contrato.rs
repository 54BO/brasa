use crate::{conversa::*, ia::*};
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::TcpListener,
    thread,
};
fn casos() -> Value {
    serde_json::from_str(include_str!("../docs/v0.5.0/casos.json")).unwrap()
}
fn completar(v: &mut Value, s: &Value) {
    if let Some(o) = s["properties"].as_object() {
        for (k, sub) in o {
            completar(&mut v[k], sub)
        }
    } else if let Some(a) = v.as_array_mut() {
        for x in a {
            completar(x, &s["items"])
        }
    }
}
pub(crate) fn proposta(x: &Value) -> Value {
    let mut v = x["ia"].clone();
    completar(&mut v, &schema());
    if let Some(alvo) = x["referencia"]["alvo"].as_u64() {
        for c in v["compras"].as_array_mut().unwrap() {
            c["alvo"] = json!(alvo);
            for i in c["itens"].as_array_mut().unwrap() {
                if i["linha"].is_null() && i["operacao"] != "adicionar" {
                    i["linha"] = x["referencia"]["linha"].clone()
                }
            }
        }
    }
    if v["acao"] == "esclarecer" {
        v["duvida"] = json!("incerteza")
    }

    v
}
#[test]
fn compra_sem_preco_preserva_peso_e_pede_so_valor() {
    for unidade in ["quilo", "quilos", "kg"] {
        let msg = format!("opa, comprei 7 {unidade} de costela hoje no Mercado Sul");
        for modo in 0..6 {
            let mut db = abrir(":memory:").unwrap();
            let mut v = proposta(
                &json!({"ia":{"acao":"nova","compras":[{"local":"Mercado Sul","itens":[{
                    "quantidade":7,"unidade":"kg","produto":"costela","trecho":format!("7 {unidade} de costela")
                }]}]}}),
            );
            match modo {
                1 => v["compras"][0]["itens"][0]["trecho"] = json!("7 kg de costela"),
                2 => v["duvida"] = json!("valor"),
                3 => v["compras"][0]["alvo"] = json!(1),
                4 => v["compras"][0]["itens"][0]["base"] = json!("medida"),
                5 => v["compras"][0]["itens"][0]["base"] = json!("item"),
                _ => (),
            }
            let hoje = "2026-12-22".parse().unwrap();
            let r = receber(&mut db, 1, 1, hoje, 1, &msg, |ctx| validar(v, &ctx)).unwrap();
            assert!(
                r.contains("Quanto pagou") && r.contains("costela") && r.contains("Mercado Sul"),
                "{modo}: {r}"
            );
            assert_eq!(
                db.query_row("select count(*) from compras", [], |r| r.get::<_, i64>(0))
                    .unwrap(),
                0
            );
            let r = receber(&mut db, 1, 2, hoje, 2, "30 o quilo", |_| panic!()).unwrap();
            assert!(r.contains("animal"), "{r}");
            let r = receber(&mut db, 1, 3, hoje, 3, "de boi", |_| panic!()).unwrap();
            assert!(r.contains("210,00"), "{r}");
            assert_eq!(
                db.query_row("select total_centavos from compras_ativas", [], |r| r
                    .get::<_, i64>(0))
                    .unwrap(),
                21000
            );
        }
    }
}
#[test]
fn sem_preco_nao_repara_evidencia_contraditoria() {
    let ctx = json!({"mensagem":"comprei 7 quilos de costela no Sul","hoje":"2026-12-22"});
    for (campo, valor) in [
        ("trecho", json!("7 kg de costela inventada")),
        ("trecho", json!("7 g de costela")),
        ("quantidade", json!(8)),
        ("unidade", json!("g")),
        ("preco", json!(700)),
        ("operacao", json!("adicionar")),
    ] {
        let mut v = proposta(
            &json!({"ia":{"acao":"nova","duvida":"valor","compras":[{"local":"Sul","itens":[{
                "produto":"costela","quantidade":7,"unidade":"kg","trecho":"7 kg de costela"
            }]}]}}),
        );
        v["compras"][0]["itens"][0][campo] = valor;
        assert!(validar(v, &ctx).is_err(), "{campo}");
    }
}
#[test]
fn cobertura() {
    let c = casos();
    let c = c.as_object().unwrap();
    let mut mensagens = 0;
    let mut reservas = 0;
    let mut longas = vec![];
    for (letra, q) in "ABCDEFGHIJK"
        .chars()
        .zip([10, 10, 15, 15, 10, 10, 10, 5, 5, 5, 5])
    {
        for j in 1..=q {
            let id = format!("{letra}{j:02}");
            let caso = &c[&id];
            assert_eq!(caso["conta"], id);
            let passos = caso["passos"].as_array().unwrap();
            for (k, p) in passos.iter().enumerate() {
                assert_eq!(p["id"], k + 1)
            }
            mensagens += passos.len();
            reservas += usize::from(caso["reserva"] == true);
            if letra == 'D' {
                longas.push(passos.len())
            }
        }
    }
    assert_eq!(reservas, 20);
    assert!(mensagens >= 200);
    longas.sort();
    assert!(longas[0] >= 5 && longas[5] >= 8 && longas[10] >= 10);
    println!("{mensagens} mensagens; D={longas:?}");
}
#[test]
fn quatro_propostas() {
    let mut cont = 0;
    for (id, caso) in casos().as_object().unwrap() {
        if caso["risco"] != true {
            continue;
        }
        let x = &caso["passos"][0];
        let t = x["texto"].as_str().unwrap();
        for modo in 0..4 {
            let mut db = abrir(":memory:").unwrap();
            let mut v = proposta(x);
            let i = &mut v["compras"][0]["itens"][0];
            match modo {
                1 => i["quantidade"] = Value::Null,
                2 => {
                    i["base"] = if i["base"] == "item" {
                        json!("unidade")
                    } else {
                        json!("item")
                    }
                }
                3 => i["trecho"] = json!("trecho que não existe"),
                _ => (),
            }
            let mut chamadas = 0;
            let r = receber(
                &mut db,
                71,
                1,
                "2026-12-21".parse().unwrap(),
                1797868800,
                t,
                |ctx| {
                    chamadas += 1;
                    validar(v, &ctx)
                },
            )
            .unwrap();
            assert_eq!(chamadas, 1);
            let(z,pend,apr):(i64,bool,i64)=db.query_row("select coalesce(sum(total_centavos),0),exists(select 1 from rascunhos),(select count(*) from locais) from compras_ativas",[],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).unwrap();
            if modo < 2 {
                assert_eq!(x["saldo"], z, "{id} {modo} {r}");
                assert!(r.contains("Anotei"))
            } else {
                assert_eq!((z, pend, apr), (0, false, 0), "{id} {modo}: {r}");
                assert!(!r.contains("Anotei"))
            }
            cont += 1;
        }
    }
    assert_eq!(cont, 120);
}
#[test]
fn falhas_http() {
    let cs = casos();
    let x = &cs["A01"]["passos"][0];
    let mut respostas = vec![];
    for (campo, valor) in [
        ("linha", json!(1)),
        ("preco", json!(9223372036854775808u64)),
        ("trecho", Value::Null),
        ("trecho", json!("a".repeat(800))),
        ("quantidade", json!(1.2345)),
        ("operacao", json!("apagar")),
        ("preco", json!("123")),
        ("extra", json!(1)),
        ("base", json!("outro")),
    ] {
        let mut v = proposta(x);
        v["compras"][0]["itens"][0][campo] = valor;
        respostas.push(v)
    }
    for modo in 0..6 {
        let mut v = proposta(x);
        match modo {
            0 => {
                v.as_object_mut().unwrap().remove("duvida");
            }
            1 => v["compras"][0]["data"] = json!("2026-02-30"),
            2 => v["acao"] = json!("consultar"),
            3 => v["compras"][0]["itens"] = json!(vec![v["compras"][0]["itens"][0].clone(); 13]),
            4 => v["compras"][0]["data"] = json!("2027-01-01"),
            _ => v["conta"] = json!(1),
        }
        respostas.push(v)
    }
    let mut reqs = respostas
        .into_iter()
        .map(|v| {
            (
                200,
                json!({"choices":[{"finish_reason":"stop","message":{"content":v.to_string()}}]})
                    .to_string(),
            )
        })
        .collect::<Vec<_>>();
    for code in [401, 429, 503, 307, 0] {
        reqs.push((code, String::new()))
    }
    reqs.push((
        200,
        json!({"choices":[{"finish_reason":"stop","message":{"refusal":"recusa"}}]}).to_string(),
    ));
    let servidor = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", servidor.local_addr().unwrap());
    let total = reqs.len();
    let h = thread::spawn(move || {
        for (code, body) in reqs {
            let (mut sock, _) = servidor.accept().unwrap();
            let mut leitor = BufReader::new(&sock);
            let mut tam = 0;
            for line in leitor.by_ref().lines() {
                let line = line.unwrap().to_lowercase();
                if line.is_empty() {
                    break;
                }
                if let Some(s) = line.strip_prefix("content-length: ") {
                    tam = s.parse().unwrap()
                }
            }
            let mut b = vec![0; tam];
            leitor.read_exact(&mut b).unwrap();
            let v: Value = serde_json::from_slice(&b).unwrap();
            assert_eq!(v["response_format"]["json_schema"]["schema"], schema());
            assert_eq!(v["reasoning_effort"], "low");
            assert!(!v.to_string().contains("TOKEN_TESTE"));
            if code != 0 {
                write!(sock,"HTTP/1.1 {code} teste\r\nLocation: /outra\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}",body.len()).unwrap()
            }
        }
    });
    let ia = Groq {
        http: reqwest::blocking::Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .retry(reqwest::retry::never())
            .build()
            .unwrap(),
        url,
        chave: "TOKEN_TESTE".into(),
    };
    for j in 0..total {
        let err = ia
            .ler(json!({"hoje":"2026-12-21","mensagem":x["texto"]}))
            .expect_err(&j.to_string());
        assert!(!err.to_string().contains("TOKEN_TESTE"))
    }
    h.join().unwrap();
}
#[test]
fn timeout_http() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/SEGREDO", listener.local_addr().unwrap());
    let ia = Groq {
        url,
        chave: "FICTICIO".into(),
        http: reqwest::blocking::Client::builder()
            .no_proxy()
            .retry(reqwest::retry::never())
            .build()
            .unwrap(),
    };
    let e = ia
        .com_limite(json!({}), std::time::Duration::from_millis(80))
        .unwrap_err();
    assert!(e.downcast_ref::<reqwest::Error>().unwrap().is_timeout());
    assert!(!e.to_string().contains("SEGREDO"));
    let _conexao = listener.accept().unwrap();
    listener.set_nonblocking(true).unwrap();
    assert!(listener.accept().is_err());
}
#[test]
fn fronteiras_de_data() {
    for (ts, data) in [
        ("2027-01-01T03:01:00Z", "2026-12-31"),
        ("2026-03-01T03:01:00Z", "2026-02-28"),
    ] {
        let ts = chrono::DateTime::parse_from_rfc3339(ts)
            .unwrap()
            .timestamp();
        let hoje = crate::telegram::data(ts).unwrap();
        let mut db = abrir(":memory:").unwrap();
        let cs = casos();
        let x = &cs["A02"]["passos"][0];
        receber(
            &mut db,
            1,
            1,
            hoje,
            ts,
            x["texto"].as_str().unwrap(),
            |ctx| validar(proposta(x), &ctx),
        )
        .unwrap();
        assert_eq!(
            db.query_row("select data_compra from itens_comprados", [], |r| r
                .get::<_, String>(0))
                .unwrap(),
            data
        );
    }
}
#[test]
fn contas_e_contexto() {
    let mut db = abrir(":memory:").unwrap();
    let cs = casos();
    let hoje = "2026-12-21".parse().unwrap();
    let x = &cs["G09"]["passos"][0];
    for conta in 1..=3 {
        let txt = x["texto"].as_str().unwrap();
        receber(&mut db, conta, 55, hoje, 100, txt, |ctx| {
            assert!(ctx["contexto"].is_null());
            validar(proposta(x), &ctx)
        })
        .unwrap();
    }
    for (conta, t) in [(2, "não"), (1, "sim"), (3, "/cancelar")] {
        receber(&mut db, conta, 53, hoje, 110, t, |_| panic!()).unwrap();
    }
    for (conta, nome) in [(2, "picnha"), (1, "picanha"), (3, "não há")] {
        let r = receber(&mut db, conta, 54, hoje, 120, "/ultima", |_| panic!()).unwrap();
        assert!(r.contains(nome));
    }
    assert_eq!(
        db.query_row(
            "select count(*) from apelidos where conta=2 and familia is null",
            [],
            |r| r.get::<_, usize>(0)
        )
        .unwrap(),
        1
    );
    for (conta, loja) in [(1, "Filial 1"), (2, "Filial 2"), (3, "Outra_conta")] {
        let t = format!("{loja} 1 kg de sal por 12");
        let mut v = proposta(&cs["A01"]["passos"][0]);
        v["compras"][0]["local"] = json!(loja);
        let i = &mut v["compras"][0]["itens"][0];
        i["produto"] = json!("sal");
        i["quantidade"] = json!(1);
        i["preco"] = json!(1200);
        i["trecho"] = json!(t);
        receber(&mut db, conta, 56, hoje, 140, &t, |ctx| validar(v, &ctx)).unwrap();
    }
    for conta in [2, 1] {
        let x = &cs["C06"]["passos"][1];
        let r = receber(
            &mut db,
            conta,
            57,
            hoje,
            150,
            x["texto"].as_str().unwrap(),
            |ctx| {
                let j = ctx.to_string();
                assert!(
                    !j.contains("Outra_conta") && !j.contains("picnha") && !j.contains("picanha")
                );
                assert!(j.contains(&format!("Filial {conta}")));
                Ok(serde_json::from_value(x["ia"].clone())?)
            },
        )
        .unwrap();
        assert!(r.contains("6 kg"));
        receber(&mut db, conta, 58, hoje, 160, "/desfazer", |_| panic!()).unwrap();
    }
    assert!(
        receber(&mut db, 3, 58, hoje, 160, "/ultima", |_| panic!())
            .unwrap()
            .contains("Outra_conta")
    );
}
#[test]
fn contexto_por_tamanho() {
    let mut db = abrir(":memory:").unwrap();
    let cs = casos();
    let x = &cs["FIN18"]["passos"][0];
    let hoje = "2026-12-21".parse().unwrap();
    for n in [1, 6, 12] {
        let mut v = proposta(x);
        let itens = v["compras"][0]["itens"].as_array_mut().unwrap();
        itens.truncate(n);
        let t = format!(
            "No Sul {}",
            itens
                .iter()
                .map(|i| i["trecho"].as_str().unwrap())
                .collect::<Vec<_>>()
                .join("; ")
        );
        let r = receber(&mut db, n as i64, 1, hoje, 100, &t, |ctx| validar(v, &ctx)).unwrap();
        assert!(r.contains("Anotei"), "{r}");
        for (idx, t) in ["aquele", "lá", "o segundo", "mesmo preço"]
            .iter()
            .enumerate()
        {
            receber(&mut db, n as i64, idx as i64 + 2, hoje, 200, t, |ctx| {
                let j = &ctx["contexto"];
                assert_eq!(j["ultima"][0]["itens"].as_array().unwrap().len(), n);
                assert!(
                    ![
                        "grupo",
                        "mensagem_origem",
                        "assinatura",
                        "conta",
                        "calculo",
                        "versao"
                    ]
                    .iter()
                    .any(|s| j.to_string().contains(s))
                );
                if idx == 0 {
                    println!("contexto {n} itens: {} bytes", j.to_string().len())
                }
                Ok(serde_json::from_value(json!({"acao":"outra"}))?)
            })
            .unwrap();
        }
    }
}
#[test]
fn mudanca_de_revisao_invalida_confirmacao() {
    let mut db = abrir(":memory:").unwrap();
    let cs = casos();
    let hoje = "2026-12-21".parse().unwrap();
    for x in &cs["C02"]["passos"].as_array().unwrap()[..2] {
        receber(
            &mut db,
            1,
            x["id"].as_i64().unwrap(),
            hoje,
            100,
            x["texto"].as_str().unwrap(),
            |_| Ok(serde_json::from_value(x["ia"].clone())?),
        )
        .unwrap();
    }
    db.execute("update origens set revisao=revisao+1", [])
        .unwrap();
    assert!(receber(&mut db, 1, 3, hoje, 120, "sim", |_| panic!()).is_err());
    assert_eq!(
        db.query_row(
            "select sum(subtotal_centavos) from itens_comprados",
            [],
            |r| r.get::<_, i64>(0)
        )
        .unwrap(),
        13500
    );
}
#[test]
fn ensaio_sem_rede() {
    let cs = casos();
    let id = std::env::var("BRASA_CASO").unwrap_or_else(|_| "D01".into());
    let passos = cs[&id]["passos"].as_array().expect("caso desconhecido");
    let alvo = passos.iter().filter(|x| x["chamadas"] == 1).count();
    println!(
        "{id}: {} turnos; {alvo} chamadas previstas; teto absoluto {}. Tokens indisponíveis sem telemetria",
        passos.len(),
        passos.len()
    );
}
#[test]
#[ignore = "Exige autorização por caso e limites Free verificados"]
fn externa_por_caso() {
    use std::env::var;
    let cs = casos();
    let id = var("BRASA_CASO").unwrap();
    assert_eq!(var("BRASA_AUTORIZAR_FREE").unwrap(), id);
    let passos = cs[&id]["passos"].as_array().unwrap();
    let teto = var("BRASA_TETO_CHAMADAS")
        .unwrap()
        .parse::<usize>()
        .unwrap();
    let pausa = var("BRASA_INTERVALO_SEG").unwrap().parse::<u64>().unwrap();
    assert!(pausa > 0 && teto > 0);
    let ia = Groq {
        chave: crate::variavel("GROQ_API_KEY").unwrap(),
        url: "https://api.groq.com/openai/v1/chat/completions".into(),
        http: reqwest::blocking::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .retry(reqwest::retry::never())
            .build()
            .unwrap(),
    };
    let mut db = abrir(":memory:").unwrap();
    let mut chamadas = 0;
    for x in passos {
        let inicio = std::time::Instant::now();
        let mut falhou = false;
        let mut duracao = 0;
        let mut rede = false;
        let r = receber(
            &mut db,
            71,
            x["id"].as_i64().unwrap(),
            "2026-12-21".parse().unwrap(),
            1797868800 + x["seg"].as_i64().unwrap(),
            x["texto"].as_str().unwrap(),
            |ctx| {
                assert!(chamadas < teto, "teto de chamadas");
                chamadas += 1;
                rede = true;
                let t = std::time::Instant::now();
                let v = ia.ler(ctx);
                duracao = t.elapsed().as_millis();
                falhou = v.is_err();
                v
            },
        )
        .unwrap();
        let (saldo,pend):(i64,bool)=db.query_row("select coalesce(sum(total_centavos),0),exists(select 1 from rascunhos) from compras_ativas",[],|r|Ok((r.get(0)?,r.get(1)?))).unwrap();
        println!(
            "{id} turno={} chamadas={chamadas} IA={duracao}ms serviço={}ms",
            x["id"],
            inicio.elapsed().as_millis()
        );
        assert!(!falhou);
        assert_eq!(x["saldo"], saldo);
        assert_eq!(x["pendente"], pend);
        assert!(
            r.to_lowercase()
                .contains(&x["resposta"].as_str().unwrap().to_lowercase())
        );
        if rede {
            thread::sleep(std::time::Duration::from_secs(pausa));
        }
    }
}
#[test]
fn ambiguidade_sem_edicao() {
    let cs = casos();
    let mut db = abrir(":memory:").unwrap();
    let hoje = "2026-12-21".parse().unwrap();
    let passos = cs["FIN13"]["passos"].as_array().unwrap();
    for x in passos {
        let r = receber(
            &mut db,
            1,
            x["id"].as_i64().unwrap(),
            hoje,
            100,
            x["texto"].as_str().unwrap(),
            |ctx| {
                let mut v = proposta(x);
                if x["id"] == 2 {
                    v["acao"] = json!("esclarecer");
                    v["duvida"] = json!("alvo");
                    v["compras"][0]["alvo"] = Value::Null;
                    v["compras"][0]["itens"][0]["linha"] = Value::Null;
                }
                validar(v, &ctx)
            },
        )
        .unwrap();
        assert_eq!(
            x["saldo"],
            db.query_row("select sum(total_centavos) from compras_ativas", [], |r| {
                r.get::<_, i64>(0)
            })
            .unwrap(),
            "{r}"
        );
    }
}
#[test]
fn ordem_e_vinculo() {
    let cs = casos();
    let hoje = "2026-12-21".parse().unwrap();
    for k in ["B01", "B04"] {
        let x = &cs[k]["passos"][0];
        for inverter in [true, false] {
            let mut db = abrir(":memory:").unwrap();
            let mut v = proposta(x);
            if inverter {
                if k == "B04" {
                    v["compras"].as_array_mut().unwrap().reverse()
                } else {
                    v["compras"][0]["itens"].as_array_mut().unwrap().reverse()
                }
            }
            let r = receber(
                &mut db,
                1,
                1,
                hoje,
                100,
                x["texto"].as_str().unwrap(),
                |ctx| validar(v, &ctx),
            )
            .unwrap();
            assert_eq!(
                x["saldo"],
                db.query_row(
                    "select sum(subtotal_centavos) from itens_comprados",
                    [],
                    |r| r.get::<_, i64>(0)
                )
                .unwrap(),
                "{r}"
            );
            assert_eq!(
                db.query_row(
                    "select count(distinct grupo) from itens_comprados where mensagem_origem=1",
                    [],
                    |r| r.get::<_, i64>(0)
                )
                .unwrap(),
                1
            );
        }
    }
}
#[test]
fn estado_v040_e_futuro() {
    let caminho = std::env::temp_dir().join(format!("brasa-v040-{}", std::process::id()));
    std::fs::create_dir(&caminho).unwrap();
    let path = caminho.join("sintetico.sqlite");
    let path = path.to_str().unwrap();
    let hoje = "2026-12-21".parse().unwrap();
    let cs = casos();
    let mut db = abrir(path).unwrap();
    for k in ["A01", "A04"] {
        let x = &cs[k]["passos"][0];
        receber(
            &mut db,
            1,
            if k == "A01" { 1 } else { 2 },
            hoje,
            100,
            x["texto"].as_str().unwrap(),
            |ctx| validar(proposta(x), &ctx),
        )
        .unwrap();
    }
    let dados: String = db
        .query_row("select dados from rascunhos", [], |r| r.get(0))
        .unwrap();
    drop(db);
    for _ in 0..2 {
        let db = abrir(path).unwrap();
        assert_eq!(
            dados,
            db.query_row("select dados from rascunhos", [], |r| r.get::<_, String>(0))
                .unwrap()
        );
        assert_eq!(
            db.query_row("select sum(total_centavos) from compras_ativas", [], |r| {
                r.get::<_, i64>(0)
            })
            .unwrap(),
            1600
        );
    }
    let db = abrir(path).unwrap();
    db.execute_batch("update rascunhos set dados=json_set(dados,'$.versao',99)")
        .unwrap();
    drop(db);
    assert!(abrir(path).is_err());
    let db = rusqlite::Connection::open(path).unwrap();
    assert_eq!(
        db.query_row("select dados->>'versao' from rascunhos", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        99
    );
    db.execute("update rascunhos set dados=?", [dados]).unwrap();
    drop(db);
    let mut db = abrir(path).unwrap();
    assert!(
        receber(&mut db, 1, 3, hoje, 130, "60/kg", |_| panic!())
            .unwrap()
            .contains("180,00")
    );
    drop(db);
    std::fs::remove_dir_all(caminho).unwrap();
}
#[test]
fn trocas_de_escopo() {
    let cs = casos();
    let hoje = "2026-12-21".parse().unwrap();
    for modo in 0..5 {
        let mut db = abrir(":memory:").unwrap();
        let x = &cs[if modo == 0 { "B04" } else { "B01" }]["passos"][0];
        let mut v = proposta(x);
        let mut t = x["texto"].as_str().unwrap().to_string();
        match modo {
            0 => {
                v["compras"][0]["local"] = json!("Bom");
                v["compras"][1]["local"] = json!("Sul")
            }
            1 => v["compras"][0]["itens"][1]["preco"] = json!(5000),
            2 => v["compras"][0]["itens"][1]["produto"] = json!("picanha"),
            3 => {
                t = "Nacional: um saco de carvão de 10".into();
                let a = v["compras"][0]["itens"].as_array_mut().unwrap();
                a.remove(0);
                a[0]["trecho"] = json!(t);
                a[0]["preco"] = json!(1000)
            }
            _ => v["compras"][0]["itens"][0]["cotacao"] = json!("g"),
        }
        let r = receber(&mut db, 1, 1, hoje, 100, &t, |ctx| validar(v, &ctx)).unwrap();
        assert!(!r.contains("Anotei"), "{modo}: {r}");
        assert_eq!(
            db.query_row("select count(*) from compras", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            0
        );
    }
}
#[test]
fn telegram_canal_edicao_e_identidade() {
    let bot = crate::telegram::Bot {
        ids: vec![31],
        url: "invalida".into(),
        ia: Groq {
            url: "invalida".into(),
            chave: "TOKEN_TESTE".into(),
            http: reqwest::blocking::Client::builder()
                .no_proxy()
                .build()
                .unwrap(),
        },
    };
    let mut db = abrir(":memory:").unwrap();
    for (tipo, remetente, edicao) in [
        ("channel", 31, false),
        ("group", 31, false),
        ("private", 32, false),
        ("private", 31, true),
    ] {
        let mut m = json!({"chat":{"id":31,"type":tipo},"from":{"id":remetente,"first_name":"PERFIL_TESTE"},"message_id":99,"date":1797868800,"text":"comprei 2 kg de sal por 10 no Sul"});
        if edicao {
            m["edit_date"] = json!(1797868900)
        }
        bot.mensagem(&mut db, &m).unwrap();
    }
    let total=db.query_row("select (select count(*) from respostas)+(select count(*) from compras)+(select count(*) from rascunhos)",[],|r|r.get::<_,i64>(0)).unwrap();
    assert_eq!(total, 0);
}
