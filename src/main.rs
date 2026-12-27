#[cfg(test)]
mod aceite;
mod compra;
mod conversa;
mod evidencia;
#[cfg(test)]
mod financeiros;
mod ia;
mod locais;
mod produtos;
#[cfg(test)]
mod propriedades;
#[cfg(test)]
mod recuperacao;
mod telegram;
#[cfg(test)]
mod testes;

use anyhow::{Context, Result, ensure};
use reqwest::blocking::Client;
use std::{env, io, time::Duration};

fn variavel(nome: &str) -> Result<String> {
    env::var(nome)
        .ok()
        .filter(|v| !v.trim().is_empty())
        .with_context(|| format!("Configure {nome} no .env"))
}

fn main() -> Result<()> {
    if std::path::Path::new(".env").exists() {
        dotenvy::from_filename(".env").map_err(|_| anyhow::anyhow!("Confira o formato do .env"))?;
    }
    let ia = ia::Groq {
        chave: variavel("GROQ_API_KEY")?,
        url: "https://api.groq.com/openai/v1/chat/completions".into(),
        http: Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .retry(reqwest::retry::never())
            .connect_timeout(Duration::from_secs(4))
            .build()?,
    };
    if env::args().nth(1).as_deref() == Some("--terminal") {
        let mut db = conversa::abrir(":memory:")?;
        println!("Brasa • teste com Groq, dados locais temporários. Ctrl+D para sair.");
        for (n, line) in io::stdin().lines().enumerate() {
            let texto = line?;
            let inicio = std::time::Instant::now();
            let r = conversa::responder(
                &mut db,
                1,
                n as i64,
                telegram::data(chrono::Utc::now().timestamp())?,
                &texto,
                |v| ia.ler(v),
            )?;
            println!("{r}\n[{} ms]", inicio.elapsed().as_millis());
        }
        return Ok(());
    }
    let ids = variavel("TELEGRAM_ALLOWED_IDS")?
        .split(',')
        .map(|s| s.trim().parse::<i64>())
        .collect::<Result<Vec<_>, _>>()?;
    ensure!(ids.iter().all(|id| *id > 0), "IDs devem ser positivos");
    let token = variavel("TELEGRAM_BOT_TOKEN")?;
    let bot = telegram::Bot {
        url: format!("https://api.telegram.org/bot{token}"),
        ids,
        ia,
    };
    bot.executar()
}
