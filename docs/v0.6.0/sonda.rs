// Módulo de teste instalado exclusivamente nos arquivos extraídos.
use crate::{conversa, ia};
use rusqlite::Connection;
use serde_json::{Value, json};
use std::{
    cell::RefCell,
    io::{BufRead, BufReader, Read, Write},
    net::TcpListener,
    thread,
};

thread_local! {
    static EVENTOS: RefCell<Vec<Value>> = const { RefCell::new(Vec::new()) };
}

pub fn evento(etapa: &str, dados: Value) {
    EVENTOS.with_borrow_mut(|v| v.push(json!([etapa, dados])));
}

fn estado(db: &Connection) -> Value {
    let mut v = json!({});
    for tabela in [
        "itens_comprados",
        "compras_ativas",
        "rascunhos",
        "locais",
        "distintos",
        "apelidos",
        "confirmacoes",
        "sugestoes_produto",
    ] {
        let mut stmt = db
            .prepare(&format!(
                "SELECT * FROM {tabela} WHERE conta=71 ORDER BY 1,2"
            ))
            .unwrap();
        let mut linhas = vec![];
        let mut rows = stmt.query([]).unwrap();
        while let Some(r) = rows.next().unwrap() {
            let mut linha = json!({});
            for (n, k) in r.as_ref().column_names().iter().enumerate() {
                use rusqlite::types::ValueRef::*;
                linha[*k] = match r.get_ref(n).unwrap() {
                    Null => Value::Null,
                    Integer(x) => json!(x),
                    Real(x) => json!(x),
                    Text(x) if *k == "dados" => serde_json::from_slice(x).unwrap(),
                    Text(x) => json!(std::str::from_utf8(x).unwrap()),
                    Blob(_) => unreachable!(),
                };
            }
            linhas.push(linha);
        }
        v[tabela] = json!(linhas);
    }
    v["centavos"] = json!(
        v["itens_comprados"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["subtotal_centavos"].as_i64().unwrap())
            .sum::<i64>()
    );
    v
}

fn http(
    client: &reqwest::blocking::Client,
    ctx: Value,
    proposta: Value,
) -> anyhow::Result<ia::Leitura> {
    let socket = TcpListener::bind("127.0.0.1:0")?;
    let url = format!("http://{}", socket.local_addr()?);
    let esperado = ctx.clone();
    let servidor = thread::spawn(move || {
        let (mut stream, _) = socket.accept().unwrap();
        let mut reader = BufReader::new(&stream);
        let mut len = None;
        loop {
            let mut linha = String::new();
            assert!(reader.read_line(&mut linha).unwrap() > 0);
            if linha == "\r\n" {
                break;
            }
            if let Some(n) = linha.to_lowercase().strip_prefix("content-length:") {
                len = Some(n.trim().parse::<usize>().unwrap());
            }
        }
        let mut body = vec![0; len.unwrap()];
        reader.read_exact(&mut body).unwrap();
        let req: Value = serde_json::from_slice(&body).unwrap();
        let dados: Value =
            serde_json::from_str(req["messages"][1]["content"].as_str().unwrap()).unwrap();
        assert_eq!(dados, esperado);
        assert_eq!(
            req["response_format"]["json_schema"]["schema"],
            ia::schema()
        );
        assert_eq!(req["response_format"]["json_schema"]["strict"], true);
        assert_eq!(req["model"], "openai/gpt-oss-120b");
        assert_eq!(req["temperature"], 0);
        assert_eq!(req["reasoning_effort"], "low");
        let resposta = json!({"choices":[{"finish_reason":"stop","message":{"content":proposta.to_string()}}]}).to_string();
        write!(stream,"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",resposta.len(),resposta).unwrap();
    });
    let resultado = ia::Groq {
        http: client.clone(),
        chave: "FICTICIA".into(),
        url,
    }
    .ler(ctx);
    servidor.join().unwrap();
    resultado
}

#[test]
fn comparar() {
    let client = reqwest::blocking::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .retry(reqwest::retry::never())
        .build()
        .unwrap();
    let casos: Value = serde_json::from_slice(&std::fs::read("entrada.json").unwrap()).unwrap();
    let mut out = std::fs::File::create("saida.jsonl").unwrap();
    for grupo in casos.as_array().unwrap() {
        for caminho in ["http", "validacao", "dominio"] {
            let mut db = conversa::abrir(":memory:").unwrap();
            let data = grupo["data"].as_str().unwrap();
            for (n, x) in grupo["turnos"].as_array().unwrap().iter().enumerate() {
                let antes = estado(&db);
                if x["somente_se_pendente"] == true && antes["rascunhos"] == json!([]) {
                    writeln!(
                        out,
                        "{}",
                        json!({"serie":grupo["serie"],"caminho":caminho,
                        "turno":x,"nao_executado":"sem pendência"})
                    )
                    .unwrap();
                    continue;
                }
                let texto = x["texto"].as_str().unwrap();
                let id = n as i64 + 1;
                let mut chamadas = 0;
                let mut contexto = Value::Null;
                let mut erro = None;
                let mut leitura = None;
                let resposta = conversa::receber(
                    &mut db,
                    71,
                    id,
                    data.parse().unwrap(),
                    (if data == "2026-12-18" {
                        1797600000
                    } else {
                        1797868800
                    }) + id,
                    texto,
                    |ctx| {
                        chamadas += 1;
                        contexto = ctx.clone();
                        let v = x["transporte"].clone();
                        let r = match caminho {
                            "http" => http(&client, ctx, v),
                            "validacao" => ia::validar(v, &ctx),
                            _ => serde_json::from_value(x["proposta"].clone()).map_err(Into::into),
                        };
                        match &r {
                            Err(e) => erro = Some(e.to_string()),
                            Ok(l) => leitura = Some(format!("{l:?}")),
                        }
                        r
                    },
                )
                .unwrap();
                let registrado: String = db
                    .query_row(
                        "select texto from respostas where conta=71 and mensagem=?",
                        [id],
                        |r| r.get(0),
                    )
                    .unwrap();
                assert_eq!(registrado, resposta);
                let eventos = EVENTOS.with_borrow_mut(std::mem::take);
                // Uma resposta local não passa pelo adaptador. Corpo disponível
                // somente para a sondagem independente, sem chamada de serviço.
                let isolado =
                    if caminho == "validacao" && chamadas == 0 && !x["transporte"].is_null() {
                        let r = ia::validar(
                            x["transporte"].clone(),
                            &json!({"mensagem":texto,"hoje":data}),
                        );
                        Some(json!({"erro":r.err().map(|e| e.to_string()),
                        "eventos":EVENTOS.with_borrow_mut(std::mem::take)}))
                    } else {
                        None
                    };
                writeln!(
                    out,
                    "{}",
                    json!({"serie":grupo["serie"],"caminho":caminho,"turno":x,
                    "data":data,"antes":antes,"depois":estado(&db),"resposta":resposta,
                    "chamadas":chamadas,"contexto":contexto,"erro":erro,"leitura":leitura,
                    "eventos":eventos,"isolado_local":isolado})
                )
                .unwrap();
            }
        }
    }
}
