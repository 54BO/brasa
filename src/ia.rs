use crate::compra::Compra;
use anyhow::{Result, ensure};
use reqwest::blocking::Client;
use serde::Deserialize;
use serde_json::{Value, json};
use std::time::Duration;

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Acao {
    Nova,
    Completar,
    Corrigir,
    Cancelar,
    Desfazer,
    Outra,
}

#[derive(Deserialize)]
pub struct Leitura {
    pub acao: Acao,
    pub pergunta: Option<String>,
    pub compra: Option<Compra>,
}

fn schema(rascunho: bool) -> Value {
    let acoes = if rascunho {
        json!(["completar", "cancelar", "outra"])
    } else {
        json!(["nova", "corrigir", "desfazer", "outra"])
    };
    let texto = json!({"type":["string","null"]});
    let dinheiro = json!({"type":["integer","null"]});
    json!({
        "type":"object","additionalProperties":false,
        "required":["acao","pergunta","compra"],
        "properties":{
            "acao":{"type":"string","enum":acoes},
            "pergunta":texto,
            "compra":{"type":["object","null"],"additionalProperties":false,
                "required":["local","data","total_informado","itens"],
                "properties":{
                    "local":texto,"data":texto,"total_informado":dinheiro,
                    "itens":{"type":"array","items":{"type":"object","additionalProperties":false,
                        "required":["produto","quantidade","unidade","preco","base"],
                        "properties":{
                            "produto":texto,"quantidade":{"type":["number","null"]},"unidade":texto,
                            "preco":dinheiro,"base":{"type":["string","null"],"enum":["item","unidade","incerta",null]}
                        }}}
                }}
        }
    })
}

pub struct Groq {
    pub http: Client,
    pub chave: String,
    pub url: String,
}
impl Groq {
    pub fn ler(&self, entrada: Value) -> Result<Leitura> {
        let contexto = &entrada["contexto"];
        let estado = if contexto["rascunho"].is_object() {
            "Há um rascunho. Se a fala responder à pergunta anterior, a ação é completar. Preço falado como 'vinte e cinco e cinquenta o quilo' significa 2550 centavos por unidade kg. '60 a carne e 20 o gelo' informa totais por item (6000 e 2000 centavos). Preserve todos os itens e preencha a resposta. Se o usuário iniciar uma compra distinta use outra e não altere o rascunho."
        } else if contexto["ultima"].is_object() {
            "Há uma última compra salva. Uma retificação como 'eram quatro na verdade' é corrigir. Uma nova compra é independente."
        } else {
            "Não há compra anterior."
        };
        let mut mensagens = vec![
            json!({"role":"system","content":format!("{}\nHoje: {}. {estado}",include_str!("instrucao.txt"),entrada["hoje"])}),
        ];
        if !contexto.is_null() {
            mensagens.push(json!({"role":"assistant","content":contexto.to_string()}));
        }
        mensagens.push(json!({"role":"user","content":entrada["mensagem"]}));
        let pedido=self.http.post(&self.url).bearer_auth(&self.chave)
            .timeout(Duration::from_secs(12))
            .json(&json!({
                "model":"openai/gpt-oss-120b","reasoning_effort":"medium","temperature":0,
                "messages":mensagens,
                "response_format":{"type":"json_schema","json_schema":{"name":"compra","strict":true,"schema":schema(contexto["rascunho"].is_object())}}
            }));
        let mut http = pedido
            .try_clone()
            .ok_or_else(|| anyhow::anyhow!("Pedido inválido"))?
            .send()?;
        if http.status() == 400 {
            let erro: Value = http.json()?;
            let codigo = erro["error"]["code"].as_str().unwrap_or("");
            if codigo != "json_validate_failed" {
                #[cfg(test)]
                eprintln!("Groq: {codigo}");
                anyhow::bail!("Pedido rejeitado");
            }
            http = pedido.send()?;
        }
        let resposta: Value = http.error_for_status()?.json()?;
        let escolha = &resposta["choices"][0];
        ensure!(escolha["finish_reason"] == "stop");
        Ok(serde_json::from_str(
            escolha["message"]["content"].as_str().unwrap_or(""),
        )?)
    }
}
