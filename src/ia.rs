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
    Consultar,
    Esclarecer,
    Outra,
}
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Consulta {
    pub escopo: Escopo,
    pub local: Option<String>,
    pub produto: Option<String>,
    pub linha: Option<usize>,
}
#[derive(Deserialize, Debug)]
#[serde(rename_all = "snake_case")]
pub enum Escopo {
    Total,
    Loja,
    Produto,
    Linha,
}
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Leitura {
    pub consulta: Option<Consulta>,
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
        "anterior":q,"destino":t,"subtotal":n,"evidencia_subtotal":t,
        "operacao":{"type":["string","null"],"enum":["editar","adicionar","remover","trocar","mover",null]}}),
    );
    let compra = objeto(
        json!({"alvo":n,"local":t,"data":t,"total_informado":n,"evidencia_total":t,"itens":{"type":"array","items":item}}),
    );
    let consulta = objeto(
        json!({"escopo":{"type":["string","null"],"enum":["total","loja","produto","linha",null]},"produto":t,"local":t,"linha":n}),
    );
    objeto(
        json!({"acao":{"type":"string","enum":["nova","completar","corrigir","consultar","esclarecer","outra"]},"consulta":consulta,"duvida":{"type":["string","null"],"enum":["alvo","valor","incerteza","negacao","intencao",null]},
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
        self.com_limite(entrada, Duration::from_secs(12))
    }
    pub(crate) fn com_limite(&self, entrada: Value, limite: Duration) -> Result<Leitura> {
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
            .timeout(limite)
            .json(&pedido)
            .send()
            .map_err(reqwest::Error::without_url)?
            .error_for_status()
            .map_err(reqwest::Error::without_url)?
            .json()
            .map_err(reqwest::Error::without_url)?;
        let e = &resposta["choices"][0];
        ensure!(e["finish_reason"] == "stop" && e["message"]["refusal"].is_null());
        let v: Value = serde_json::from_str(e["message"]["content"].as_str().unwrap_or(""))?;

        #[cfg(test)]
        if let Some(uso) = resposta["usage"]["total_tokens"].as_u64() {
            eprintln!(
                "entrada={} saída={} tokens={uso}",
                resposta["usage"]["prompt_tokens"], resposta["usage"]["completion_tokens"]
            )
        }
        validar(v, &entrada)
    }
}

// Um único peso explícito sem valor permite pedir o preço. Não usar esta
// normalização em correções, em lotes nem para aceitar uma proposta com dinheiro.
fn normalizar_sem_preco(v: &mut Value, texto: &str) {
    use crate::{compra, evidencia, locais::chave};
    if v["acao"] != "nova"
        || !(v["duvida"].is_null() || v["duvida"] == "valor")
        || !v["total_conjunto"].is_null()
        || v["compras"].as_array().unwrap().len() != 1
    {
        return;
    }
    let c = &v["compras"][0];
    if !c["total_informado"].is_null()
        || c["itens"].as_array().unwrap().len() != 1
        || !(c["alvo"].is_null() || c["alvo"] == 1)
    {
        return;
    }
    let i = &c["itens"][0];
    let (Some(produto), Some(unidade), Some(trecho)) = (
        i["produto"].as_str(),
        i["unidade"].as_str(),
        i["trecho"].as_str(),
    ) else {
        return;
    };
    if !i["preco"].is_null()
        || !i["subtotal"].is_null()
        || !i["operacao"].is_null()
        || !i["linha"].is_null()
        || !i["conteudo"].is_null()
        || !i["anterior"].is_null()
        || !chave(texto).contains(&chave(produto))
        || trecho.chars().count() > 600
    {
        return;
    }
    let tokens = evidencia::tokens(texto);
    let mut numeros = tokens
        .iter()
        .enumerate()
        .filter(|(_, s)| s.starts_with(|x: char| x.is_ascii_digit()));
    let Some((n, valor)) = numeros.next() else {
        return;
    };
    let Some(u) = tokens.get(n + 1) else { return };
    let medida = compra::unidade(u);
    let Ok(q) = serde_json::from_value::<compra::Quantidade>(i["quantidade"].clone()) else {
        return;
    };
    if numeros.next().is_some()
        || !matches!(medida.as_str(), "kg" | "g" | "L" | "ml")
        || medida != compra::unidade(unidade)
        || compra::decimal(valor, 3) != Some(q.0)
    {
        return;
    }
    // Reconstruir o trecho somente quando a única diferença é a grafia
    // da unidade da quantidade. A evidência final deve continuar literal.
    let trecho = chave(trecho);
    let literal = chave(texto);
    if !literal.contains(&trecho) {
        let mut palavras: Vec<_> = trecho.split_whitespace().collect();
        let Some(pos) = palavras
            .windows(2)
            .position(|par| par[0] == valor && compra::unidade(par[1]) == medida)
        else {
            return;
        };
        palavras[pos + 1] = u;
        let corrigido = palavras.join(" ");
        if !literal.contains(&corrigido) {
            return;
        }
        v["compras"][0]["itens"][0]["trecho"] = json!(corrigido);
    }
    v["duvida"] = Value::Null;
    v["compras"][0]["alvo"] = Value::Null;
    let item = &mut v["compras"][0]["itens"][0];
    item["base"] = Value::Null;
    item["cotacao"] = Value::Null;
}

// O formato de transporte não admite chaves de persistência, cálculos nem IDs.
pub(crate) fn validar(mut v: Value, entrada: &Value) -> Result<Leitura> {
    ensure!(formato(&v, &schema()));
    use crate::{
        compra::{MAX, Quantidade},
        evidencia,
        locais::chave,
    };
    let texto = entrada["mensagem"].as_str().unwrap_or("");
    normalizar_sem_preco(&mut v, texto);
    let limite = |v: &Value, max: usize| {
        v.is_null()
            || v.as_str()
                .is_some_and(|s| !s.trim().is_empty() && s.chars().count() <= max)
    };
    let preco = |v: &Value| v.is_null() || v.as_i64().is_some_and(|x| (1..=MAX).contains(&x));
    let indice =
        |v: &Value| v.is_null() || v.as_u64().is_some_and(|x| x > 0 && x <= usize::MAX as u64);
    let nova = v["acao"] == "nova";
    let consulta = v["acao"] == "consultar";
    let ambigua = v["acao"] == "esclarecer"
        && v["duvida"] == "alvo"
        && v["compras"].as_array().is_some_and(|a| a.len() == 1);
    if ambigua {
        let c = &v["compras"][0];
        ensure!(
            c["local"].is_null()
                && c["total_informado"].is_null()
                && c["data"].is_null()
                && c["itens"].as_array().is_some_and(|a| a.len() == 1)
                && c["itens"][0]["operacao"].is_null()
        );
    }
    let mutacao = nova || v["acao"] == "completar" || v["acao"] == "corrigir";
    let duvida = v.as_object_mut().unwrap().remove("duvida").unwrap();
    ensure!((v["acao"] == "esclarecer") != duvida.is_null());
    ensure!(
        preco(&v["total_conjunto"])
            && v["total_conjunto"].is_null() == v["evidencia_total"].is_null()
            && limite(&v["evidencia_total"], 300)
    );
    if !consulta {
        ensure!(
            v["consulta"]
                .as_object()
                .unwrap()
                .values()
                .all(Value::is_null)
        );
        v["consulta"] = Value::Null;
    } else {
        let q = &v["consulta"];
        ensure!(
            limite(&q["produto"], 70)
                && limite(&q["local"], 80)
                && indice(&q["linha"])
                && (q["escopo"] == "linha") != q["linha"].is_null()
                && (q["escopo"] == "produto") != q["produto"].is_null()
                && (q["escopo"] == "loja") != q["local"].is_null()
        );
    }
    ensure!(mutacao || v["total_conjunto"].is_null());
    let cs = v["compras"].as_array_mut().unwrap();
    ensure!(cs.len() <= 12 && (mutacao || ambigua) != cs.is_empty());
    let mut n = 0;
    for c in cs {
        ensure!(
            limite(&c["local"], 80)
                && indice(&c["alvo"])
                && (nova || ambigua) == c["alvo"].is_null()
                && preco(&c["total_informado"])
                && limite(&c["evidencia_total"], 300)
                && c["total_informado"].is_null() == c["evidencia_total"].is_null()
        );
        if c["itens"].as_array().unwrap().is_empty() {
            ensure!(
                !nova
                    && ["local", "data", "total_informado"]
                        .iter()
                        .any(|k| !c[k].is_null())
            )
        }
        if let Some(d) = c["data"].as_str() {
            let data: chrono::NaiveDate = d.parse()?;
            ensure!(
                data <= entrada["hoje"]
                    .as_str()
                    .unwrap_or("")
                    .parse::<chrono::NaiveDate>()?
            );
        }
        let loja = c["local"].as_str().map(String::from);
        for i in c["itens"].as_array_mut().unwrap() {
            n += 1;
            ensure!(n <= 12);
            let trecho = i["trecho"].as_str().unwrap();
            ensure!(limite(&i["trecho"], 600) && chave(texto).contains(&chave(trecho)));
            ensure!(
                limite(&i["produto"], 70)
                    && limite(&i["destino"], 80)
                    && indice(&i["linha"])
                    && preco(&i["preco"])
                    && preco(&i["subtotal"])
            );
            for campo in ["quantidade", "conteudo", "anterior"] {
                if !i[campo].is_null() {
                    let q: Quantidade = serde_json::from_value(i[campo].clone())?;
                    ensure!((1..=100_000_000).contains(&q.0));
                }
            }
            ensure!(
                i["conteudo"].is_null() == i["unidade_conteudo"].is_null()
                    && (i["base"] == "medida") != i["cotacao"].is_null()
            );
            let mover = i["operacao"] == "mover";
            let add = i["operacao"] == "adicionar";
            ensure!(
                mover != i["destino"].is_null() && (nova || add || ambigua) == i["linha"].is_null()
            );
            if !nova && !add && !mover && i["operacao"] != "remover" {
                ensure!(
                    [
                        "produto",
                        "quantidade",
                        "unidade",
                        "preco",
                        "base",
                        "conteudo"
                    ]
                    .iter()
                    .any(|k| !i[k].is_null())
                        || i["operacao"] == "trocar"
                );
            }
            if nova {
                ensure!(i["operacao"].is_null() && i["anterior"].is_null())
            }
            if mover || i["operacao"] == "remover" {
                ensure!(
                    [
                        "preco",
                        "base",
                        "quantidade",
                        "unidade",
                        "conteudo",
                        "subtotal"
                    ]
                    .iter()
                    .all(|k| i[k].is_null())
                );
            }
            if let Some(p) = i["produto"].as_str() {
                ensure!(!p.contains('/') && !crate::produtos::normal(p).is_empty());
                ensure!(crate::produtos::normal(trecho).contains(&crate::produtos::normal(p)));
            }
            if let Some(u) = i["unidade"].as_str() {
                ensure!(
                    evidencia::tokens(trecho)
                        .iter()
                        .any(|s| crate::compra::unidade(s) == crate::compra::unidade(u))
                );
            }
            let mut copia: crate::compra::Item = {
                let mut m = i.clone();
                for k in ["subtotal", "evidencia_subtotal"] {
                    m.as_object_mut().unwrap().remove(k);
                }
                serde_json::from_value(m)?
            };
            let antes = (copia.base, copia.preco, copia.cotacao.clone());
            evidencia::conferir(&mut copia, texto, false, loja.as_deref())?;
            if let Some(p) = antes.1 {
                ensure!(
                    copia.preco == Some(p)
                        && antes.0.is_none_or(
                            |b| Some(b) == copia.base || b == crate::compra::Base::Incerta
                        )
                        && antes
                            .2
                            .is_none_or(|u| Some(crate::compra::unidade(&u)) == copia.cotacao)
                );
            }
            if antes.1.is_none()
                && let Some(b) = antes.0
                && b != crate::compra::Base::Incerta
            {
                if copia.preco.is_some() {
                    ensure!(copia.base == Some(b))
                } else if !nova && b == crate::compra::Base::Medida {
                    let u = crate::compra::unidade(i["cotacao"].as_str().unwrap());
                    ensure!(evidencia::tokens(trecho).windows(2).any(|w| matches!(
                        w[0].as_str(),
                        "/" | "o" | "por"
                    ) && crate::compra::unidade(
                        &w[1]
                    )
                        == u));
                } else {
                    ensure!(nova)
                }
            }
            let sub = i["subtotal"].as_i64();
            ensure!(sub.is_none() == i["evidencia_subtotal"].is_null());
            if let Some(s) = sub {
                let mut e = i["evidencia_subtotal"].as_str().map(String::from);
                evidencia::total(Some(s), &mut e, trecho)?;
                ensure!(copia.subtotal_informado == Some(s));
            }
            let obj = i.as_object_mut().unwrap();
            obj.remove("evidencia_subtotal");
            obj.remove("subtotal");
            obj.insert("subtotal_informado".into(), json!(sub));
        }
    }
    Ok(serde_json::from_value(v)?)
}
