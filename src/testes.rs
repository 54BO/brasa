use crate::{conversa::*, ia::*, telegram::*};
use rusqlite::Connection;
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::TcpListener,
    thread,
};

fn exemplo() -> Value {
    json!({"acao":"nova","pergunta":null,"compra":{"local":"Mercado X","data":null,"total_informado":null,
        "itens":[{"produto":"contra-filé","quantidade":3,"unidade":"kg","preco":3990,"base":"unidade"}]}})
}
fn simular(db: &mut Connection, n: i64, v: Value) -> String {
    responder(db, 1, n, data(1797600000).unwrap(), "texto", |_| {
        Ok(serde_json::from_value(v)?)
    })
    .unwrap()
}
fn comando(db: &mut Connection, id: i64, n: i64, s: &str) -> String {
    responder(db, id, n, data(1797600000).unwrap(), s, |_| {
        panic!("IA inesperada")
    })
    .unwrap()
}
fn soma(db: &Connection) -> i64 {
    db.query_row(
        "SELECT coalesce(sum(subtotal_centavos),0) FROM itens_comprados",
        [],
        |r| r.get(0),
    )
    .unwrap()
}

fn compra_em(nome: &str) -> Value {
    let mut v = exemplo();
    v["compra"]["local"] = json!(nome);
    v
}

fn produto(s: &str) -> Value {
    let mut v = exemplo();
    v["compra"]["itens"][0]["produto"] = json!(s);
    v
}

#[test]
fn familias_e_variantes() {
    let mut db = abrir(":memory:").unwrap();
    for (n, (entrada, descricao, familia)) in [
        ("CONTRA", "contra-filé", "contra-filé"),
        ("contra file", "contra-filé", "contra-filé"),
        (
            "contrafile Angus Marca-X",
            "contra-filé Angus Marca-X",
            "contra-filé",
        ),
        ("picanha Angus", "picanha Angus", "picanha"),
        ("picanha de porco", "picanha suína", "picanha suína"),
        ("vacio", "vazio", "vazio"),
        ("fraldinha", "fraldinha", "fraldinha"),
        ("tulipa", "tulipa de frango", "tulipa de frango"),
        ("drumet", "coxinha da asa", "coxinha da asa"),
        ("ceva", "cerveja", "cerveja"),
        ("cacetinhos", "pão francês", "pão francês"),
        ("carvao vegetal", "carvão", "carvão"),
    ]
    .into_iter()
    .enumerate()
    {
        let r = simular(&mut db, n as i64, produto(entrada));
        assert!(r.contains(descricao), "{r}");
        let valor: String = db
            .query_row(
                "SELECT familia FROM itens_comprados ORDER BY compra_id DESC LIMIT 1",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(valor, familia);
    }
}

#[test]
fn corrigir_apenas_o_corte_preserva_complementos() {
    let mut db = abrir(":memory:").unwrap();
    let mut v = produto("picnha angus");
    v["compra"]["itens"][0]["quantidade"] = json!(5);
    v["compra"]["itens"][0]["preco"] = json!(39000);
    v["compra"]["itens"][0]["base"] = json!("item");
    assert!(simular(&mut db, 1, v).contains("Quis dizer “picanha Angus”"));
    assert_eq!(soma(&db), 0);
    let r = comando(&mut db, 1, 2, "sim");
    assert!(r.contains("picanha Angus · R$ 390,00 (R$ 78,00/kg)"));
    assert!(
        simular(&mut db, 3, produto("picnha Marca-X maturada"))
            .contains("picanha Marca-X maturada")
    );
    assert!(simular(&mut db, 4, produto("picnha")).contains("de picanha ·"));
    assert!(simular(&mut db, 5, produto("picnha suína")).contains("Quis dizer “picanha suína”"));
    assert!(comando(&mut db, 1, 6, "sim").contains("picanha suína"));
    assert_eq!(
        db.query_row(
            "SELECT count(*) FROM itens_comprados WHERE familia='picanha'",
            [],
            |r| r.get::<_, i64>(0)
        )
        .unwrap(),
        3
    );
    assert_eq!(
        db.query_row(
            "SELECT categoria FROM itens_comprados ORDER BY compra_id DESC LIMIT 1",
            [],
            |r| r.get::<_, String>(0)
        )
        .unwrap(),
        "Suínos"
    );
}

#[test]
fn grafia_complemento_e_local_na_mesma_compra() {
    let mut db = abrir(":memory:").unwrap();
    simular(&mut db, 1, compra_em("Mercado Prado"));
    let mut v = produto("fraldnha hereford  premium");
    v["compra"]["local"] = json!("Mercado Prato");
    assert!(simular(&mut db, 2, v).contains("fraldinha Hereford premium"));
    assert!(comando(&mut db, 1, 3, "sim").contains("Mercado Prado"));
    assert_eq!(soma(&db), 11970);
    let r = comando(&mut db, 1, 4, "sim");
    assert!(r.contains("Mercado Prado") && r.contains("fraldinha Hereford premium"));
    assert_eq!(soma(&db), 23940);
}

#[test]
fn produto_confirmado_lembrado_por_conta() {
    let mut db = abrir(":memory:").unwrap();
    let p = simular(&mut db, 1, produto("picnha"));
    assert!(p.contains("Quis dizer “picanha”"));
    assert_eq!(soma(&db), 0);
    assert_eq!(comando(&mut db, 1, 2, "talvez"), p);
    assert!(comando(&mut db, 1, 3, "sim").contains("de picanha"));
    assert!(simular(&mut db, 4, produto("picnha")).contains("de picanha"));
    let r = responder(&mut db, 2, 1, data(1797600000).unwrap(), "texto", |_| {
        Ok(serde_json::from_value(produto("picnha"))?)
    })
    .unwrap();
    assert_eq!(r, p);
    assert!(comando(&mut db, 2, 2, "não").contains("de picnha"));
    let r = responder(&mut db, 2, 3, data(1797600000).unwrap(), "texto", |_| {
        Ok(serde_json::from_value(produto("picnha"))?)
    })
    .unwrap();
    assert!(r.contains("de picnha"));
}

#[test]
fn especies_multiplas_e_correcao() {
    let mut db = abrir(":memory:").unwrap();
    let mut v = produto("costela");
    v["compra"]["itens"]
        .as_array_mut()
        .unwrap()
        .push(produto("coração")["compra"]["itens"][0].clone());
    assert!(simular(&mut db, 1, v).contains("costela de qual animal"));
    assert!(comando(&mut db, 1, 2, "de porco").contains("coração de qual animal"));
    assert_eq!(soma(&db), 0);
    let r = comando(&mut db, 1, 3, "galinha");
    assert!(r.contains("costela suína") && r.contains("coração de frango"));
    let mut v = produto("paleta");
    v["acao"] = json!("corrigir");
    assert!(simular(&mut db, 4, v).contains("paleta de qual animal"));
    assert_eq!(soma(&db), 23940);
    assert!(comando(&mut db, 1, 5, "cordeiro").contains("Corrigi"));
    assert_eq!(soma(&db), 11970);
    assert_eq!(
        db.query_row("SELECT categoria FROM itens_comprados", [], |r| r
            .get::<_, String>(0))
            .unwrap(),
        "Ovinos"
    );
}

#[test]
fn classificacao_de_legado_nao_altera_dados() {
    let mut db = abrir(":memory:").unwrap();
    let dados = produto("contra")["compra"].to_string();
    db.execute(
        "INSERT INTO compras(conta,dados,total_centavos) VALUES(1,?,11970)",
        [&dados],
    )
    .unwrap();
    crate::produtos::iniciar(&mut db).unwrap();
    crate::produtos::iniciar(&mut db).unwrap();
    assert_eq!(
        db.query_row("SELECT dados FROM compras", [], |r| r.get::<_, String>(0))
            .unwrap(),
        dados
    );
    assert_eq!(
        db.query_row("SELECT familia FROM itens_comprados", [], |r| r
            .get::<_, String>(0))
            .unwrap(),
        "contra-filé"
    );
    assert_eq!(soma(&db), 11970);
}

#[test]
fn grafia_alias_e_isolamento() {
    let mut db = abrir(":memory:").unwrap();
    assert!(simular(&mut db, 1, compra_em("acougue  da vila")).contains("Açougue da Vila"));
    assert!(simular(&mut db, 2, compra_em("AÇOUGUE DA VILA")).contains("Anotei"));
    let duvida = simular(&mut db, 3, compra_em("açougue da vilaa"));
    assert!(duvida.contains("Quis dizer"));
    assert_eq!(soma(&db), 23940);
    assert_eq!(comando(&mut db, 1, 4, "talvez"), duvida);
    assert!(comando(&mut db, 1, 5, "sim!").contains("Açougue da Vila ·"));
    assert!(comando(&mut db, 1, 5, "sim!").contains("Anotei"));
    assert_eq!(soma(&db), 35910);
    assert!(simular(&mut db, 6, compra_em("acougue da vilaa")).contains("Açougue da Vila ·"));
    let r = responder(&mut db, 2, 1, data(1797600000).unwrap(), "texto", |_| {
        Ok(serde_json::from_value(compra_em("acougue da vilaa"))?)
    })
    .unwrap();
    assert!(r.contains("Açougue da Vilaa ·"));
}

#[test]
fn nomes_distintos_cancelamento_e_filiais() {
    let mut db = abrir(":memory:").unwrap();
    simular(&mut db, 1, compra_em("Mercado Rosa"));
    assert!(simular(&mut db, 2, compra_em("Mercado Rocha")).contains("Quis dizer"));
    comando(&mut db, 1, 3, "cancelar");
    assert_eq!(soma(&db), 11970);
    assert!(simular(&mut db, 4, compra_em("Mercado Rocha")).contains("Quis dizer"));
    assert!(comando(&mut db, 1, 5, "não").contains("Mercado Rocha ·"));
    assert!(simular(&mut db, 6, compra_em("Mercado Rocha")).contains("Anotei"));
    assert!(comando(&mut db, 1, 7, "/revisar").contains("Não encontrei"));
    assert!(simular(&mut db, 8, compra_em("Supermercado Avenida 1")).contains("Anotei"));
    assert!(simular(&mut db, 9, compra_em("Supermercado Avenida 2")).contains("Anotei"));
}

#[test]
fn revisao_de_legado_preserva_originais() {
    let mut db = abrir(":memory:").unwrap();
    for nome in ["emporio do vale", "Empório do Vle"] {
        db.execute(
            "INSERT INTO compras(conta,dados,total_centavos) VALUES (1,?,11970)",
            [compra_em(nome)["compra"].to_string()],
        )
        .unwrap();
    }
    crate::locais::importar(&mut db).unwrap();
    let contar = || "SELECT count(distinct estabelecimento) FROM itens_comprados";
    assert!(comando(&mut db, 1, 1, "/revisar").contains("Empório do Vale"));
    assert_eq!(
        db.query_row(contar(), [], |r| r.get::<_, i64>(0)).unwrap(),
        2
    );
    assert!(comando(&mut db, 1, 2, "sim").contains("Agrupei"));
    crate::locais::importar(&mut db).unwrap();
    assert_eq!(
        db.query_row(contar(), [], |r| r.get::<_, i64>(0)).unwrap(),
        1
    );
    assert_eq!(
        db.query_row("SELECT dados->>'local' FROM compras WHERE id=2", [], |r| {
            r.get::<_, String>(0)
        })
        .unwrap(),
        "Empório do Vle"
    );
    assert_eq!(soma(&db), 23940);
}

#[test]
fn custo_por_medida_sem_alterar_total() {
    let mut db = abrir(":memory:").unwrap();
    for (n, (q, u, esperado)) in [
        (2, "kg", "R$ 33,50/kg"),
        (3, "kg", "≈ R$ 22,33/kg"),
        (500, "g", "R$ 134,00/kg"),
        (2, "saco", "R$ 33,50/saco"),
    ]
    .into_iter()
    .enumerate()
    {
        let mut v = exemplo();
        let i = &mut v["compra"]["itens"][0];
        i["base"] = json!("item");
        i["preco"] = json!(6700);
        i["quantidade"] = json!(q);
        i["unidade"] = json!(u);
        let r = simular(&mut db, n as i64, v);
        assert!(r.contains(esperado) && r.contains("R$ 67,00"));
    }
    assert_eq!(soma(&db), 26800);
}

#[test]
fn conta_correcao_reentrega_e_desfazer() {
    let mut db = abrir(":memory:").unwrap();
    let r = simular(&mut db, 1, exemplo());
    assert!(r.contains("119,70"));
    assert_eq!(comando(&mut db, 1, 1, "reentrega"), r);
    assert!(comando(&mut db, 2, 1, "/ultima").contains("não há"));
    let mut v = exemplo();
    v["acao"] = json!("corrigir");
    v["compra"]["itens"][0]["quantidade"] = json!(0.5);
    assert!(simular(&mut db, 2, v).contains("Corrigi"));
    assert_eq!(soma(&db), 1995);
    assert!(comando(&mut db, 1, 3, "desfazer").contains("Desfiz"));
    assert_eq!(soma(&db), 0);
}

#[test]
fn preco_individual_e_conferencia() {
    let mut db = abrir(":memory:").unwrap();
    let mut v = exemplo();
    let c = &mut v["compra"];
    c["total_informado"] = json!(12000);
    c["itens"][0]["preco"] = Value::Null;
    c["itens"]
        .as_array_mut()
        .unwrap()
        .push(json!({"produto":"carvão","quantidade":1,"unidade":"saco","preco":null,"base":null}));
    let r = simular(&mut db, 1, v.clone());
    assert!(r.contains("carvão") && r.contains("contra-filé"));
    v["acao"] = json!("completar");
    v["compra"]["total_informado"] = Value::Null;
    v["compra"]["itens"][0]["preco"] = json!(3000);
    v["compra"]["itens"][1]["base"] = json!("item");
    v["compra"]["itens"][1]["preco"] = json!(4000);
    assert!(simular(&mut db, 2, v.clone()).contains("130,00"));
    assert_eq!(soma(&db), 0);
    v["compra"]["itens"][1]["preco"] = json!(3000);
    assert!(simular(&mut db, 3, v).contains("Anotei"));
    assert_eq!(soma(&db), 12000);
}

#[test]
fn pendencia_e_cancelamento() {
    let mut db = abrir(":memory:").unwrap();
    let mut v = exemplo();
    v["compra"]["local"] = Value::Null;
    v["compra"]["itens"][0]["preco"] = Value::Null;
    let r = simular(&mut db, 1, v);
    assert!(r.contains("onde") && r.contains("quanto"));
    assert!(comando(&mut db, 2, 2, "cancelar").contains("Não há"));
    assert!(comando(&mut db, 1, 2, "cancelar").contains("Cancelei"));
    assert_eq!(soma(&db), 0);
}

#[test]
fn plano_futuro_nao_registra() {
    let mut db = abrir(":memory:").unwrap();
    let mut v = exemplo();
    v["compra"]["data"] = json!("2026-12-19");
    assert!(simular(&mut db, 1, v).contains("compras já feitas"));
    assert_eq!(soma(&db), 0);
}

#[test]
fn valores_invalidos_e_ia_indisponivel() {
    let mut db = abrir(":memory:").unwrap();
    for (n, (k, x)) in [
        ("preco", json!(-1)),
        ("quantidade", json!(0)),
        ("base", json!("incerta")),
        ("unidade", Value::Null),
    ]
    .into_iter()
    .enumerate()
    {
        let mut v = exemplo();
        v["compra"]["itens"][0][k] = x;
        simular(&mut db, n as i64, v);
        comando(&mut db, 1, 100 + n as i64, "cancelar");
    }
    assert!(simular(&mut db, 10, json!({})).contains("Nada foi alterado"));
    assert_eq!(soma(&db), 0);
}

#[test]
fn telegram_e_groq_http_simulados() {
    let server = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", server.local_addr().unwrap());
    let bot = Bot {
        ids: vec![42],
        url: url.clone(),
        ia: Groq {
            url: format!("{url}/ia"),
            chave: "teste".into(),
            http: reqwest::blocking::Client::builder()
                .no_proxy()
                .build()
                .unwrap(),
        },
    };
    let servidor = thread::spawn(move || {
        let mut rotas = vec![];
        for _ in 0..3 {
            let (mut stream, _) = server.accept().unwrap();
            let mut leitor = BufReader::new(&stream);
            let mut linha = String::new();
            leitor.read_line(&mut linha).unwrap();
            let caminho = linha.split_whitespace().nth(1).unwrap();
            let mut tamanho = 0;
            for l in leitor.by_ref().lines() {
                let l = l.unwrap().to_lowercase();
                if l.is_empty() {
                    break;
                }
                if let Some(n) = l.strip_prefix("content-length: ") {
                    tamanho = n.parse().unwrap();
                }
            }
            let mut buf = vec![0; tamanho];
            leitor.read_exact(&mut buf).unwrap();
            let body: Value = serde_json::from_slice(&buf).unwrap();
            rotas.push(caminho.to_owned());
            let r=if caminho=="/ia"{
                assert_eq!(body["response_format"]["json_schema"]["strict"],true);
                assert!(!body.to_string().contains("chat_id"));
                json!({"choices":[{"finish_reason":"stop","message":{"content":exemplo().to_string()}}]})
            }else{
                assert_eq!(body["chat_id"],42);
                if caminho=="/sendMessage"{assert!(body["text"].as_str().unwrap().contains("119,70"));}
                json!({"ok":true,"result":true})
            }.to_string();
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{}",
                r.len(),
                r
            )
            .unwrap();
        }
        rotas.sort();
        assert_eq!(rotas, ["/ia", "/sendChatAction", "/sendMessage"]);
    });
    let mut db = abrir(":memory:").unwrap();
    for (id, tipo) in [(41, "private"), (42, "group"), (42, "private")] {
        bot.mensagem(
            &mut db,
            &json!({"chat":{"id":id,"type":tipo},"from":{"id":id},"message_id":1,"date":1797600000,
            "text":"3k contra filé mercado x 39,90 o kg"}),
        )
        .unwrap();
    }
    servidor.join().unwrap();
    assert_eq!(soma(&db), 11970);
}

#[test]
#[ignore = "envia 8 mensagens reais à Groq, com possível repetição em erro de JSON"]
fn portugues_real() {
    dotenvy::dotenv().ok();
    let ia = Groq {
        http: reqwest::blocking::Client::new(),
        chave: crate::variavel("GROQ_API_KEY").unwrap(),
        url: "https://api.groq.com/openai/v1/chat/completions".into(),
    };
    let mut db = abrir(":memory:").unwrap();
    for (n, (s, total)) in [
        ("comprei 3 kilos de contra filé no mercado x", 0),
        ("saiu trinta e nove e noventa o quilo", 11970),
        ("opa eram dois quilos na verdade", 7980),
        ("amanhã vou comprar 5kg de picanha a 90 o kg no Extra", 7980),
        (
            "Assaí: 2 kg de alcatra e um saco de carvão, 120 no total",
            7980,
        ),
        ("90 a alcatra e 30 o carvão", 19980),
        ("3k, contra-filé, Atacadão, 150 reais tudo", 34980),
        (
            "lá no açougue do Zé peguei meio quilo de linguiça, deu quinze conto",
            36480,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        // Espaçar chamadas do teste para respeitar a cota de tokens do plano Free.
        if n > 0 {
            thread::sleep(std::time::Duration::from_secs(14));
        }
        let inicio = std::time::Instant::now();
        let r = responder(&mut db, 1, n as i64, data(1797600000).unwrap(), s, |v| {
            ia.ler(v)
        })
        .unwrap();
        println!("{s} → {r} ({:?})", inicio.elapsed());
        assert!(!r.contains("Nada foi alterado"));
        assert_eq!(soma(&db), total);
    }
}
