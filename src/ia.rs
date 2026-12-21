use crate::compra::Compra;
use anyhow::{Result, ensure};
use reqwest::blocking::Client;
use serde::Deserialize;
use serde_json::{Value, json};
use std::time::Duration;

#[derive(Deserialize, PartialEq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum Acao {
    Nova,
    Completar,
    Corrigir,
    Outra,
}
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Leitura {
    pub acao: Acao,
    pub pergunta: Option<String>,
    #[serde(default)]
    pub compras: Vec<Compra>,
    pub total_conjunto: Option<i64>,
    pub evidencia_total: Option<String>,
}
fn objeto(p: Value) -> Value {
    json!({"type":"object","additionalProperties":false,"required":p.as_object().unwrap().keys().collect::<Vec<_>>(),"properties":p})
}
pub fn schema() -> Value {
    let t = json!({"type":["string","null"]});
    let n = json!({"type":["integer","null"]});
    let q = json!({"type":["number","null"]});
    let item = objeto(
        json!({"linha":n,"produto":t,"quantidade":q,"unidade":t,"conteudo":q,"unidade_conteudo":t,
        "preco":n,"base":{"type":["string","null"],"enum":["unidade","medida","item","incerta",null]},
        "cotacao":t,"trecho":{"type":"string"},
        "operacao":{"type":["string","null"],"enum":["adicionar","remover","trocar",null]}}),
    );
    let compra = objeto(
        json!({"alvo":n,"local":t,"data":t,"total_informado":n,"evidencia_total":t,"itens":{"type":"array","items":item}}),
    );
    objeto(
        json!({"acao":{"type":"string","enum":["nova","completar","corrigir","outra"]},"pergunta":t,
        "compras":{"type":"array","items":compra},"total_conjunto":n,"evidencia_total":t}),
    )
}
fn formato(v: &Value, s: &Value) -> bool {
    if let Some(p) = s["properties"].as_object() {
        return v.as_object().is_some_and(|o| {
            o.len() == p.len()
                && p.iter()
                    .all(|(k, f)| o.get(k).is_some_and(|x| formato(x, f)))
        });
    }
    if s["type"] == "array" {
        return v
            .as_array()
            .is_some_and(|a| a.iter().all(|v| formato(v, &s["items"])));
    }
    let tipo = |t: &Value| match t.as_str() {
        Some("string") => v.is_string(),
        Some("null") => v.is_null(),
        Some("number") => v.is_number(),
        Some("integer") => v.is_i64() || v.is_u64(),
        _ => false,
    };
    let tipos = &s["type"];
    s["enum"].as_array().is_none_or(|a| a.contains(v))
        && (tipo(tipos) || tipos.as_array().is_some_and(|a| a.iter().any(tipo)))
}
pub struct Groq {
    pub http: Client,
    pub chave: String,
    pub url: String,
}
impl Groq {
    pub fn ler(&self, entrada: Value) -> Result<Leitura> {
        let schema = schema();
        let pedido = json!({
            "model":"openai/gpt-oss-120b","reasoning_effort":"low","temperature":0,
            "messages":[
                {"role":"system","content":include_str!("instrucao.txt")},
                {"role":"user","content":entrada.to_string()}
            ],
            "response_format":{"type":"json_schema","json_schema":{"name":"compras","strict":true,"schema":schema}}
        });
        let resposta: Value = self
            .http
            .post(&self.url)
            .bearer_auth(&self.chave)
            .timeout(Duration::from_secs(12))
            .json(&pedido)
            .send()?
            .error_for_status()?
            .json()?;
        let e = &resposta["choices"][0];
        ensure!(e["finish_reason"] == "stop" && e["message"]["refusal"].is_null());
        let v: Value = serde_json::from_str(e["message"]["content"].as_str().unwrap_or(""))?;
        ensure!(formato(&v, &schema));
        #[cfg(test)]
        if let Some(uso) = resposta["usage"]["total_tokens"].as_u64() {
            eprintln!("tokens={uso}")
        }
        Ok(serde_json::from_value(v)?)
    }
}
