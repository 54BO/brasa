use crate::{
    compra::Compra,
    ia::{Acao, Leitura},
    locais::{self, Decisao},
    produtos,
};
use anyhow::{Result, ensure};
use chrono::NaiveDate;
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::{Value, json};

const AJUDA: &str = "Sou o Brasa! Me conta o que comprou, onde e quanto pagou por item. Ex.: “Peguei 2 kg de fraldinha no Assaí por 90 reais”. Pode corrigir depois ou dizer “desfazer”.";
const DUVIDA: &str = "Não consegui conferir esses dados. Pode explicar de outro jeito?";

pub fn abrir(caminho: &str) -> Result<Connection> {
    let mut db = Connection::open(caminho)?;
    db.execute_batch(include_str!("banco.sql"))?;
    locais::importar(&mut db)?;
    produtos::iniciar(&mut db)?;
    Ok(db)
}

pub fn responder(
    db: &mut Connection,
    conta: i64,
    id: i64,
    hoje: NaiveDate,
    texto: &str,
    interpretar: impl FnOnce(Value) -> Result<Leitura>,
) -> Result<String> {
    let tx = db.transaction()?;
    if let Some(r) = tx
        .query_row(
            "SELECT texto FROM respostas WHERE conta=? AND mensagem=?",
            (conta, id),
            |r| r.get(0),
        )
        .optional()?
    {
        return Ok(r);
    }
    let resposta = processar(&tx, conta, hoje, texto.trim(), interpretar)?;
    tx.execute(
        "INSERT INTO respostas VALUES (?,?,?)",
        params![conta, id, resposta],
    )?;
    tx.commit()?;
    Ok(resposta)
}

fn processar(
    db: &Connection,
    conta: i64,
    hoje: NaiveDate,
    texto: &str,
    interpretar: impl FnOnce(Value) -> Result<Leitura>,
) -> Result<String> {
    let ultima = db
        .query_row(
            "SELECT id,dados FROM compras_ativas WHERE conta=? ORDER BY id DESC LIMIT 1",
            [conta],
            |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)),
        )
        .optional()?;
    let rascunho = db
        .query_row(
            "SELECT dados,pergunta,alvo FROM rascunhos WHERE conta=?",
            [conta],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, Option<i64>>(2)?,
                ))
            },
        )
        .optional()?;
    let local = |acao| Leitura {
        acao,
        compra: None,
        pergunta: None,
    };
    let produto = if let Some((dados, p, _)) = &rascunho {
        produtos::responder(db, conta, texto, dados, p)?
    } else {
        produtos::Resposta::Livre
    };
    let decisao = locais::decidir(db, conta, texto)?;
    let leitura = match decisao {
        Decisao::Resposta(r) => return Ok(r),
        Decisao::Continuar(nome) => {
            let mut c: Compra = serde_json::from_str(
                &rascunho
                    .as_ref()
                    .ok_or_else(|| anyhow::anyhow!("Sem rascunho"))?
                    .0,
            )?;
            c.local = Some(nome);
            Leitura {
                acao: Acao::Completar,
                compra: Some(c),
                pergunta: None,
            }
        }
        Decisao::Livre => match produto {
            produtos::Resposta::Continuar(c) => Leitura {
                acao: Acao::Completar,
                compra: Some(c),
                pergunta: None,
            },
            produtos::Resposta::Repetir => return Ok(rascunho.as_ref().unwrap().1.clone()),
            produtos::Resposta::Livre => match texto.to_lowercase().as_str() {
                "/revisar" if rascunho.is_none() => return locais::revisar(db, conta),
                "/revisar" => {
                    return Ok(
                        "Conclua ou cancele a compra atual antes de revisar os locais.".into(),
                    );
                }
                "/start" | "/ajuda" | "oi" | "olá" | "" => return Ok(AJUDA.into()),
                "/cancelar" | "cancelar" => local(Acao::Cancelar),
                "/desfazer" | "desfazer" => local(Acao::Desfazer),
                "/ultima" | "última compra" => {
                    return match &ultima {
                        Some((_, s)) => Ok(serde_json::from_str::<Compra>(s)?.resumo()),
                        None => Ok("Ainda não há compras.".into()),
                    };
                }
                _ => {
                    let contexto = if let Some((s, p, _)) = &rascunho {
                        json!({"rascunho":serde_json::from_str::<Value>(s)?,"pergunta_anterior":p})
                    } else if let Some((_, s)) = &ultima {
                        json!({"ultima":serde_json::from_str::<Value>(s)?})
                    } else {
                        Value::Null
                    };
                    match interpretar(json!({"hoje":hoje,"contexto":contexto,"mensagem":texto})) {
                        Ok(l) => l,
                        Err(e) => {
                            let status =
                                e.downcast_ref::<reqwest::Error>().and_then(|e| e.status());
                            eprintln!("Falha de interpretação. HTTP: {status:?}");
                            return Ok(if status.is_some_and(|s|s==429){
                        "Atingi o limite da IA. Nada foi alterado. Reenvie quando a cota renovar."
                    }else{"Não consegui consultar a IA agora. Nada foi alterado. Pode reenviar daqui a pouco?"}.into());
                        }
                    }
                }
            },
        },
    };
    let limpar = || db.execute("DELETE FROM rascunhos WHERE conta=?", [conta]);
    let alvo = match leitura.acao {
        Acao::Outra => {
            return Ok(match rascunho {
                Some((_, p, _)) => format!(
                    "Ainda temos uma compra em aberto. {p} Ou diga “cancelar” para começar outra."
                ),
                None => AJUDA.into(),
            });
        }
        Acao::Cancelar => {
            return Ok(if limpar()? == 1 {
                "Cancelei o rascunho."
            } else {
                "Não há rascunho para cancelar."
            }
            .into());
        }
        Acao::Desfazer => {
            if rascunho.is_some() {
                return Ok("Há um rascunho aberto. Diga “cancelar” para descartá-lo antes de desfazer uma compra.".into());
            }
            let Some((id, s)) = ultima else {
                return Ok("Não há compra para desfazer.".into());
            };
            db.execute(
                "UPDATE compras SET desfeita_em=CURRENT_TIMESTAMP WHERE conta=? AND id=?",
                (conta, id),
            )?;
            return Ok(format!(
                "Desfiz a compra:\n{}",
                serde_json::from_str::<Compra>(&s)?.resumo()
            ));
        }
        Acao::Nova if rascunho.is_none() => None,
        Acao::Completar if rascunho.is_some() => rascunho.as_ref().unwrap().2,
        Acao::Corrigir if rascunho.is_none() && ultima.is_some() => Some(ultima.unwrap().0),
        _ => {
            return Ok(if let Some((_, p, _)) = rascunho {
                format!(
                    "Ainda temos uma compra em aberto. {p} Ou diga “cancelar” e reenvie a nova compra."
                )
            } else {
                "Não encontrei uma compra para isso. Pode me contar a compra completa?".into()
            });
        }
    };
    let pergunta = leitura.pergunta;
    if pergunta
        .as_ref()
        .is_some_and(|p| !p.ends_with('?') || p.len() > 350)
    {
        return Ok(DUVIDA.into());
    }
    let Some(mut c) = leitura.compra else {
        return Ok(pergunta.unwrap_or(DUVIDA.into()));
    };
    if let Some((dados, _, _)) = &rascunho {
        let anterior: Compra = serde_json::from_str(dados)?;
        if c.itens.len() < anterior.itens.len() {
            return Ok(
                "Ficou faltando um item do rascunho. Pode repetir os itens com os preços?".into(),
            );
        }
        c.total_informado = c.total_informado.or(anterior.total_informado);
        c.data = c.data.or(anterior.data);
        c.local = c.local.or(anterior.local);
    }
    if c.data.is_some_and(|d| d > hoje) {
        return Ok("Só registro compras já feitas. Quando comprar, me conta quanto pagou.".into());
    }
    if c.validar(hoje).is_err() {
        return Ok(DUVIDA.into());
    }
    let completa = pergunta.is_none() && c.pendencia().is_none();
    let mut pendencia = produtos::conferir(db, conta, &mut c, completa)?
        .or(pergunta)
        .or_else(|| c.pendencia());
    if pendencia.is_none()
        && let Some(nome) = c.local.as_mut()
    {
        pendencia = locais::conferir(db, conta, nome)?;
    }
    let dados = serde_json::to_string(&c)?;
    if let Some(p) = pendencia {
        db.execute(
            "INSERT OR REPLACE INTO rascunhos VALUES (?,?,?,?)",
            params![conta, dados, p, alvo],
        )?;
        return Ok(p);
    }
    let verbo = if let Some(id) = alvo {
        ensure!(db.execute("UPDATE compras SET dados=?,total_centavos=? WHERE conta=? AND id=? AND desfeita_em IS NULL",
            params![dados,c.total(),conta,id])?==1);
        "Corrigi"
    } else {
        db.execute(
            "INSERT INTO compras(conta,dados,total_centavos) VALUES (?,?,?)",
            params![conta, dados, c.total()],
        )?;
        "Anotei"
    };
    let id = alvo.unwrap_or_else(|| db.last_insert_rowid());
    locais::vincular(db, conta, id, c.local.as_deref().unwrap())?;
    produtos::vincular(db, conta, id, &c)?;
    limpar()?;
    Ok(format!("{verbo} ✅\n{}", c.resumo()))
}
