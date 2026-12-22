use crate::{conversa, ia::Groq};
use anyhow::{Context, Result, ensure};
use chrono::{DateTime, FixedOffset, NaiveDate};
use rusqlite::Connection;
use serde_json::{Value, json};
use std::{thread, time::Duration};

pub struct Bot {
    pub url: String,
    pub ids: Vec<i64>,
    pub ia: Groq,
}

pub fn data(ts: i64) -> Result<NaiveDate> {
    Ok(DateTime::from_timestamp(ts, 0)
        .context("Data inválida")?
        .with_timezone(&FixedOffset::west_opt(3 * 3600).unwrap())
        .date_naive())
}

impl Bot {
    fn api(&self, metodo: &str, body: Value) -> Result<Value> {
        let segundos = match metodo {
            "getUpdates" => 35,
            "sendChatAction" => 2,
            _ => 8,
        };
        let mut r: Value = self
            .ia
            .http
            .post(format!("{}/{metodo}", self.url))
            .timeout(Duration::from_secs(segundos))
            .json(&body)
            .send()?
            .error_for_status()?
            .json()?;
        ensure!(r["ok"] == true);
        Ok(r["result"].take())
    }

    pub fn mensagem(&self, db: &mut Connection, m: &Value) -> Result<()> {
        let Some(id) = m["chat"]["id"].as_i64() else {
            return Ok(());
        };
        if m.get("edit_date").is_some()
            || m["chat"]["type"] != "private"
            || m["from"]["id"] != id
            || !self.ids.contains(&id)
        {
            return Ok(());
        }
        let inicio = std::time::Instant::now();
        let mut duracao_ia = Duration::ZERO;
        let mut espera = Duration::ZERO;
        let resposta = if let Some(texto) = m["text"].as_str() {
            let mid = m["message_id"].as_i64().context("Mensagem inválida")?;
            let ts = m["date"].as_i64().context("Data ausente")?;
            conversa::receber(db, id, mid, data(ts)?, ts, texto, |v| {
                let ia = std::time::Instant::now();
                let resultado = thread::scope(|scope| {
                    scope.spawn(|| {
                        let _ = self.api("sendChatAction", json!({"chat_id":id,"action":"typing"}));
                    });
                    let r = self.ia.ler(v);
                    duracao_ia = ia.elapsed();
                    r
                });
                espera = ia.elapsed() - duracao_ia;
                resultado
            })?
        } else {
            "Por enquanto, me conte a compra por texto.".into()
        };
        let envio = std::time::Instant::now();
        let local = envio.duration_since(inicio) - duracao_ia - espera;
        self.api(
            "sendMessage",
            json!({"chat_id":id,"text":resposta,"link_preview_options":{"is_disabled":true}}),
        )?;
        eprintln!(
            "Local: {} µs; IA: {} ms; espera de digitação: {} ms; envio: {} ms; total: {} ms",
            local.as_micros(),
            duracao_ia.as_millis(),
            espera.as_millis(),
            envio.elapsed().as_millis(),
            inicio.elapsed().as_millis()
        );
        Ok(())
    }

    pub fn executar(&self) -> Result<()> {
        self.api("getMe", json!({}))
            .map_err(|_| anyhow::anyhow!("Confira a conexão e o token do Telegram"))?;
        let mut db = conversa::abrir("brasa.sqlite")?;
        let mut offset = 0;
        eprintln!("Brasa conectado ao Telegram.");
        loop {
            let lote = self.api(
                "getUpdates",
                json!({"offset":offset,"timeout":25,"allowed_updates":["message"]}),
            );
            let Ok(Value::Array(updates)) = lote else {
                eprintln!(
                    "Falha ao receber mensagens. Confira a rede, webhook ou outra instância."
                );
                thread::sleep(Duration::from_secs(4));
                continue;
            };
            for update in updates {
                let uid = update["update_id"].as_i64().context("Update sem ID")?;
                if let Err(e) = self.mensagem(&mut db, &update["message"]) {
                    let status = e.downcast_ref::<reqwest::Error>().and_then(|e| e.status());
                    eprintln!("Erro no processamento ou envio. HTTP: {status:?}");
                    if !status.is_some_and(|s| s.as_u16() == 403 || s.as_u16() == 400) {
                        thread::sleep(Duration::from_secs(3));
                        break;
                    }
                }
                offset = uid + 1;
            }
        }
    }
}
