// Exclusivo das cópias privadas. O processo controlador autoriza um turno por vez.
use crate::{conversa, ia};
use serde_json::{Value, json};
use std::io::{Write, stdin, stdout};
use std::time::Instant;

const URL: &str = "https://api.groq.com/openai/v1/chat/completions";

fn informar(v: Value) {
    println!("ETAPA5 {v}");
    stdout().flush().unwrap();
}

fn linha() -> String {
    let mut s = String::new();
    assert!(stdin().read_line(&mut s).unwrap() > 0);
    s.trim_end().to_owned()
}

// Só metadados permitidos e conteúdo final; não serializar o cliente ou o pedido.
pub fn resposta(http: reqwest::blocking::Response) -> anyhow::Result<Value> {
    let mut limites = json!({});
    for k in [
        "x-ratelimit-limit-requests",
        "x-ratelimit-limit-tokens",
        "x-ratelimit-remaining-requests",
        "x-ratelimit-remaining-tokens",
    ] {
        limites[k] = json!(
            http.headers()
                .get(k)
                .and_then(|v| v.to_str().ok()?.parse::<u64>().ok())
        );
    }
    let status = http.status().as_u16();
    informar(json!({"http":status,"limites":limites}));
    let http = http.error_for_status()?;
    anyhow::ensure!(status == 200);
    let r: Value = http.json()?;
    informar(json!({
        "modelo":r["model"], "fim":r["choices"][0]["finish_reason"],
        "conteudo":r["choices"][0]["message"]["content"],
        "entrada":r["usage"]["prompt_tokens"], "saida":r["usage"]["completion_tokens"],
        "total":r["usage"]["total_tokens"]
    }));
    Ok(r)
}

#[test]
fn par() -> anyhow::Result<()> {
    let client = reqwest::blocking::Client::builder()
        .no_proxy()
        .https_only(true)
        .redirect(reqwest::redirect::Policy::none())
        .retry(reqwest::retry::never())
        .build()?;
    let mut db = conversa::abrir(":memory:")?;
    db.execute_batch("CREATE TEMP TABLE anteriores AS SELECT * FROM apelidos")?;
    let data = "2026-12-21".parse()?;
    let pares: Value = serde_json::from_str(include_str!("mensagens.json"))?;
    let textos: Vec<String> = serde_json::from_value(pares[linha()].clone())?;
    for (n, texto) in textos.iter().enumerate() {
        assert_eq!(linha(), "turno");
        let id = n as i64 + 1;
        let antes = estado(&db);
        let mut chamadas = 0;
        let mut falha = false;
        let mut ia_us = 0;
        let mut espera_us = 0;
        let inicio = Instant::now();
        let resposta = conversa::receber(&mut db, 71, id, data, 1797868800 + id, texto, |ctx| {
            assert!(!texto.starts_with('/'));
            assert_eq!(ctx["mensagem"], *texto);
            assert_eq!(ctx["hoje"], "2026-12-21");
            chamadas += 1;
            let espera = Instant::now();
            informar(json!({"contexto":ctx}));
            let chave = linha();
            espera_us = espera.elapsed().as_micros();
            anyhow::ensure!(chave.starts_with("gsk_"));
            let ia = ia::Groq {
                http: client.clone(),
                chave,
                url: URL.into(),
            };
            let t = Instant::now();
            let resultado = ia.ler(ctx);
            ia_us = t.elapsed().as_micros();
            falha = resultado.is_err();
            resultado
        })?;
        let turno_us = inicio.elapsed().as_micros();
        let depois = estado(&db);
        let persistida: String = db.query_row(
            "SELECT texto FROM respostas WHERE conta=71 AND mensagem=?",
            [id],
            |r| r.get(0),
        )?;
        let repetida = conversa::receber(&mut db, 71, id, data, 1797868800 + id, texto, |_| {
            panic!("segunda interpretação")
        })?;
        let estavel = repetida == resposta && persistida == resposta && estado(&db) == depois;
        let f01 = texto != "No Sul, 2 kg de picanha por 150" || conferir_f01(&db)?;
        informar(json!({
            "antes":antes, "depois":depois, "resposta":resposta, "chamadas":chamadas,
            "ia_us":ia_us, "turno_us":turno_us - espera_us, "espera_us":espera_us,
            "reentrega":estavel, "f01":f01,
            "erro":falha.then_some("falha de transporte ou leitura")
        }));
    }
    Ok(())
}
