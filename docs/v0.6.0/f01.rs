// Somente nas cópias privadas de f01_local.py. Não abre conexão.
use crate::{conversa, ia};
use serde_json::{Value, json};
use std::sync::atomic::{AtomicUsize, Ordering};

const TEXTO: &str = "No Sul, 2 kg de picanha por 150";
const DATA: &str = "2026-12-21";
static PEDIDOS: AtomicUsize = AtomicUsize::new(0);

pub fn simular(pedido: reqwest::blocking::Request) -> Value {
    assert_eq!(PEDIDOS.fetch_add(1, Ordering::SeqCst), 0);
    let corpo = pedido.body().unwrap().as_bytes().unwrap();
    let v: Value = serde_json::from_slice(corpo).unwrap();
    assert_eq!(v["model"], "openai/gpt-oss-120b");
    assert_eq!(v["temperature"], 0);
    assert_eq!(v["reasoning_effort"], "low");
    let formato = &v["response_format"];
    assert_eq!(formato["type"], "json_schema");
    assert_eq!(formato["json_schema"]["strict"], true);
    assert_eq!(formato["json_schema"]["schema"], ia::schema());
    let ctx = json!({"mensagem": TEXTO, "hoje": DATA, "contexto": null});
    assert_eq!(
        v["messages"],
        json!([
            {"role":"system", "content": include_str!("instrucao.txt")},
            {"role":"user", "content": ctx.to_string()}
        ])
    );
    json!({"choices":[{"finish_reason":"stop","message":{"content":include_str!("f01.json")}}]})
}

#[test]
fn compra() -> anyhow::Result<()> {
    let mut db = conversa::abrir(":memory:")?;
    // A conta 0 já contém os apelidos do catálogo antes de receber a mensagem.
    db.execute_batch("CREATE TEMP TABLE anteriores AS SELECT * FROM apelidos")?;
    let ia = ia::Groq {
        http: reqwest::blocking::Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .retry(reqwest::retry::never())
            .build()?,
        chave: "FICTICIA".into(),
        url: "http://127.0.0.1:0/".into(),
    };
    let data = DATA.parse()?;
    let resposta = conversa::receber(&mut db, 71, 1, data, 1797868801, TEXTO, |v| ia.ler(v))?;
    assert_eq!(
        resposta,
        "Anotei ✅\nSul · 21/12/2026\n2 kg de picanha · R$ 150,00 (R$ 75,00/kg)"
    );
    // Reentrega do mesmo ID: recuperar a resposta sem invocar novamente o interpretador.
    let repetida = conversa::receber(&mut db, 71, 1, data, 1797868801, TEXTO, |_| {
        panic!("segunda interpretação")
    })?;
    assert_eq!(repetida, resposta);
    assert_eq!(PEDIDOS.load(Ordering::SeqCst), 1);
    let correto: bool = db.query_row(
        "SELECT (SELECT count(*) FROM compras)=1
          AND (SELECT count(*) FROM compras_ativas WHERE conta=71 AND total_centavos=15000)=1
          AND (SELECT count(*) FROM itens_comprados)=1
          AND EXISTS (SELECT 1 FROM itens_comprados WHERE conta=71 AND mensagem_origem=1
             AND data_compra=?1 AND estabelecimento='Sul' AND produto='picanha'
             AND quantidade=2 AND unidade='kg' AND base='item' AND cotacao IS NULL
             AND preco_centavos=15000 AND subtotal_centavos=15000 AND custo_centavos=7500)
          AND NOT EXISTS (SELECT 1 FROM rascunhos)
          AND NOT EXISTS (SELECT 1 FROM confirmacoes)
          AND NOT EXISTS (SELECT * FROM apelidos EXCEPT SELECT * FROM anteriores)
          AND NOT EXISTS (SELECT * FROM anteriores EXCEPT SELECT * FROM apelidos)
          AND NOT EXISTS (SELECT 1 FROM distintos)
          AND NOT EXISTS (SELECT 1 FROM sugestoes_produto)",
        [DATA],
        |r| r.get(0),
    )?;
    assert!(correto, "compra, pendência ou preferência divergente");
    println!("F01.1 simulado: {resposta}");
    std::fs::write("f01.ok", "F01.1")?;
    Ok(())
}
