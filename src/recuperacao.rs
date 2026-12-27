use crate::{conversa::*, financeiros::estado, ia};
mod continuidade;
mod pos_reserva;
use rusqlite::Connection;
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::TcpListener,
    thread,
};

fn item(t: &str, nome: &str, q: Value, u: &str, preco: Value) -> Value {
    json!({"trecho":t,"linha":null,"produto":nome,"quantidade":q,"unidade":u,
        "preco":preco,"base":null,"cotacao":null,"conteudo":null,
        "unidade_conteudo":null,"operacao":null})
}

fn compra(loja: Value, itens: Vec<Value>) -> Value {
    json!({"local":loja,"alvo":null,"data":null,"total_informado":null,
        "evidencia_total":null,"itens":itens})
}

fn nova(itens: Vec<Value>) -> Value {
    json!({"acao":"nova","pergunta":null,"total_conjunto":null,"evidencia_total":null,
        "compras":[compra(json!("Sul"),itens)]})
}

fn completar(t: &str) -> Value {
    let mut v = nova(vec![]);
    v["acao"] = json!("completar");
    let mut i = item(t, "", Value::Null, "", json!(3500));
    i["unidade"] = Value::Null;
    i["produto"] = Value::Null;
    v["compras"][0] = compra(Value::Null, vec![i]);
    v
}

struct Ensaio {
    db: Connection,
    http: Option<reqwest::blocking::Client>,
    id: i64,
}

fn ambos(teste: impl Fn(&mut Ensaio)) {
    for http in [false, true] {
        teste(&mut Ensaio {
            db: abrir(":memory:").unwrap(),
            http: http.then(|| {
                reqwest::blocking::Client::builder()
                    .no_proxy()
                    .redirect(reqwest::redirect::Policy::none())
                    .retry(reqwest::retry::never())
                    .build()
                    .unwrap()
            }),
            id: 0,
        });
    }
}

fn ler(
    http: Option<&reqwest::blocking::Client>,
    ctx: Value,
    v: Value,
) -> anyhow::Result<ia::Leitura> {
    let Some(cliente) = http else {
        anyhow::ensure!(!v.is_null());
        return Ok(serde_json::from_value(v)?);
    };
    let socket = TcpListener::bind("127.0.0.1:0")?;
    let url = format!("http://{}", socket.local_addr()?);
    let esperado = ctx.clone();
    let servidor = thread::spawn(move || {
        let (mut s, _) = socket.accept().unwrap();
        let mut reader = BufReader::new(&s);
        let mut len = None;
        for line in reader.by_ref().lines() {
            let line = line.unwrap();
            if line.is_empty() {
                break;
            }
            if let Some(n) = line.to_lowercase().strip_prefix("content-length:") {
                len = Some(n.trim().parse::<usize>().unwrap());
            }
        }
        let mut buf = vec![0; len.unwrap()];
        reader.read_exact(&mut buf).unwrap();
        let req: Value = serde_json::from_slice(&buf).unwrap();
        let recebido: Value =
            serde_json::from_str(req["messages"][1]["content"].as_str().unwrap()).unwrap();
        assert_eq!(recebido, esperado);
        assert_eq!(req["response_format"]["json_schema"]["strict"], true);
        let status = if v.is_null() { 503 } else { 200 };
        let body =
            json!({"choices":[{"finish_reason":"stop","message":{"content":v.to_string()}}]})
                .to_string();
        write!(
            s,
            "HTTP/1.1 {status} teste\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        )
        .unwrap();
    });
    let r = ia::Groq {
        http: cliente.clone(),
        chave: "ficticia".into(),
        url,
    }
    .ler(ctx);
    servidor.join().unwrap();
    r
}

impl Ensaio {
    fn enviar(&mut self, texto: &str, v: Value) -> String {
        self.id += 1;
        let data = "2026-12-21".parse().unwrap();
        let mut chamadas = 0;
        let r = receber(
            &mut self.db,
            71,
            self.id,
            data,
            1797868800 + self.id,
            texto,
            |ctx| {
                chamadas += 1;
                assert_eq!(ctx["mensagem"], texto);
                ler(self.http.as_ref(), ctx, v)
            },
        )
        .unwrap();
        assert_eq!(chamadas, 1, "{texto}");
        let depois = estado(&self.db);
        assert_eq!(
            receber(&mut self.db, 71, self.id, data, 0, texto, |_| panic!()).unwrap(),
            r
        );
        assert_eq!(estado(&self.db), depois);
        r
    }
    fn bloquear(&mut self, texto: &str, v: Value) {
        let antes = estado(&self.db);
        let r = self.enviar(texto, v);
        assert!(
            !r.starts_with("Anotei") && !r.starts_with("Corrigi"),
            "{texto}: {r}"
        );
        assert_eq!(antes, estado(&self.db), "{texto}: {r}");
    }
    fn saldo(&self) -> i64 {
        self.db
            .query_row(
                "select coalesce(sum(subtotal_centavos),0) from itens_comprados",
                [],
                |r| r.get(0),
            )
            .unwrap()
    }
    fn pendente(&self) -> Value {
        let s: String = self
            .db
            .query_row("select dados from rascunhos", [], |r| r.get(0))
            .unwrap();
        serde_json::from_str(&s).unwrap()
    }
}

#[test]
fn milhar_e_decimal_por_unidade() {
    ambos(|e| {
        for (s, u, q, total) in [
            ("1.500", "g", json!(1500), 4500),
            ("1.500", "ml", json!(1500), 4500),
            ("1.500", "kg", json!(1.5), 4500),
            ("0.500", "kg", json!(0.5), 1500),
            ("1,500", "g", json!(1.5), 5),
            ("0.500", "ml", json!(0.5), 2),
        ] {
            let den = if u == "ml" { "litro" } else { "kg" };
            let t = format!("No Sul {s} {u} de arroz a 30 o {den}");
            let antes = e.saldo();
            let r = e.enviar(&t, nova(vec![item(&t, "arroz", q, u, json!(3000))]));
            assert_eq!(e.saldo() - antes, total, "{t}: {r}");
        }
    });
}

#[test]
fn milhar_proposta_decimal_incompativel() {
    ambos(|e| {
        let t = "No Sul 1.500 g de frango por 27";
        e.bloquear(
            t,
            nova(vec![item(t, "frango", json!(1.5), "g", json!(2700))]),
        );
    });
}

#[test]
fn grafias_originais_da_matriz_em_g_e_ml() {
    ambos(|e| {
        for (s, milhar, fracao) in [
            ("1.001", 1001, json!(1.001)),
            ("1.999", 1999, json!(1.999)),
            ("13.678", 13678, json!(13.678)),
        ] {
            for u in ["g", "ml"] {
                let t = format!("{s} {u} de maminha R$ 1,00 cada no Sul");
                e.bloquear(
                    &t,
                    nova(vec![item(&t, "maminha", fracao.clone(), u, json!(100))]),
                );
                let antes = e.saldo();
                let r = e.enviar(
                    &t,
                    nova(vec![item(&t, "maminha", json!(milhar), u, json!(100))]),
                );
                assert_eq!(e.saldo() - antes, milhar * 100, "{t}: {r}");
            }
        }
    });
}

#[test]
fn referencia_redundante_nunca_edita() {
    ambos(|e| {
        let t = "No Sul 1 kg de sal por 5";
        e.enviar(t, nova(vec![item(t, "sal", json!(1), "kg", json!(500))]));
        let t = "No Sul 2 kg de sal por 10";
        let mut v = nova(vec![item(t, "sal", json!(2), "kg", json!(1000))]);
        v["compras"][0]["alvo"] = json!(1);
        v["compras"][0]["itens"][0]["linha"] = json!(1);
        e.bloquear(&format!("Errei, {t}"), v.clone());
        let mut troca = v.clone();
        troca["compras"][0]["itens"][0]["operacao"] = json!("trocar");
        e.bloquear(t, troca);
        let r = e.enviar(t, v);
        assert!(r.starts_with("Anotei"), "{r}");
        assert_eq!(e.saldo(), 1500);
        assert_eq!(estado(&e.db)["compras_ativas"].as_array().unwrap().len(), 2);
    });
}

#[test]
fn fracao_nao_usa_filial_ou_valor_negado() {
    ambos(|e| {
        let t = "Na Loja 3 e meio kg de arroz por 30";
        let mut v = nova(vec![item(t, "arroz", json!(3.5), "kg", json!(3000))]);
        v["compras"][0]["local"] = json!("Loja 3");
        e.bloquear(t, v);
        let t = "No Sul 3 e meio kg de arroz por 30, não é arroz";
        e.bloquear(
            t,
            nova(vec![item(t, "arroz", json!(3.5), "kg", json!(3000))]),
        );
    });
}

#[test]
fn fracao_e_pedido_explicito() {
    ambos(|e| {
        for fim in ["anota?", "pode anotar?", "consegue anotar?"] {
            let t = format!("Comprei no Sul 3 e meio kg de arroz a 30 o kg, {fim}");
            let antes = e.saldo();
            let r = e.enviar(
                &t,
                nova(vec![item(&t, "arroz", json!(3.5), "kg", json!(3000))]),
            );
            assert_eq!(e.saldo() - antes, 10500, "{r}");
        }
    });
}

#[test]
fn perguntas_negacoes_sinais_e_escopo() {
    ambos(|e| {
        for t in [
            "Será que comprei no Sul 2 kg de arroz por 30, anota?",
            "Não comprei no Sul 2 kg de arroz por 30, anota?",
            "Comprei no Sul 2 kg de arroz por 30, não anota?",
            "Comprei no Sul 2 kg de arroz por 30, já anotou?",
            "Comprei no Sul 2 kg de arroz por 30?",
            "Se comprei no Sul 2 kg de arroz por 30, pode anotar?",
            "Comprei no Sul 2 kg de arroz por -30, anota?",
            "Comprei no Sul 2 kg de arroz por 30 ou 35, anota?",
        ] {
            e.bloquear(t, nova(vec![item(t, "arroz", json!(2), "kg", json!(3000))]));
        }
        for t in [
            "No Sul −3 e meio kg de arroz por 30",
            "No Sul não 3 e meio kg de arroz por 30",
        ] {
            e.bloquear(
                t,
                nova(vec![item(t, "arroz", json!(3.5), "kg", json!(3000))]),
            );
        }
    });
}

#[test]
fn trecho_decimal_e_unidade_em_lote() {
    ambos(|e| {
        let t = "No Sul 2,50 quilos de arroz por 12,90 e 3 kg de sal por 9";
        let v = nova(vec![
            item(
                "2.5 kg de arroz por 12.9",
                "arroz",
                json!(2.5),
                "kg",
                json!(1290),
            ),
            item("3 quilos de sal por 9", "sal", json!(3), "kg", json!(900)),
        ]);
        for outro in ["-9", "não 9", "8", "9 e 1 kg de feijão por 2"] {
            e.bloquear(&t.replace("por 9", &format!("por {outro}")), v.clone());
        }
        let r = e.enviar(t, v);
        assert_eq!(e.saldo(), 2190, "{r}");
        assert_eq!(
            estado(&e.db)["itens_comprados"].as_array().unwrap().len(),
            2
        );
    });
}

#[test]
fn total_decimal_so_no_escopo_certo() {
    ambos(|e| {
        let t = "No Sul 2 kg de arroz por 12,90 e 3 kg de sal por 9, total 21,90";
        let mut v = nova(vec![
            item(
                "2 kg de arroz por 12,90",
                "arroz",
                json!(2),
                "kg",
                json!(1290),
            ),
            item("3 kg de sal por 9", "sal", json!(3), "kg", json!(900)),
        ]);
        v["compras"][0]["total_informado"] = json!(2190);
        v["compras"][0]["evidencia_total"] = json!("total 21.9");
        for s in ["-21,90", "21,91", "não 21,90"] {
            e.bloquear(&t.replace("21,90", s), v.clone());
        }
        let r = e.enviar(t, v);
        assert_eq!(e.saldo(), 2190, "{r}");
    });
}

#[test]
fn pergunta_ou_proposta_nao_substitui_evidencia() {
    ambos(|e| {
        let t = "No Sul 2,5 quilos de arroz a 12,90/kg";
        let mut v = nova(vec![item(
            "2.50 kg de arroz a 12.90/quilo",
            "arroz",
            Value::Null,
            "kg",
            Value::Null,
        )]);
        v["pergunta"] = json!("Anotei?");
        e.bloquear(t, v.clone());
        v["pergunta"] = json!("Quanto pagou?");
        e.bloquear(t, v.clone());
        v["pergunta"] = Value::Null;
        let r = e.enviar(t, v);
        assert_eq!(e.saldo(), 3225, "{r}");
    });
}

#[test]
fn lacuna_de_valor_com_pergunta_e_referencia_redundante() {
    ambos(|e| {
        let t = "No Sul 2,50 quilos de arroz";
        let mut v = nova(vec![item(
            "2.5 kg de arroz",
            "arroz",
            json!(2.5),
            "kg",
            Value::Null,
        )]);
        v["pergunta"] = json!("Quanto pagou?");
        v["compras"][0]["alvo"] = json!(1);
        let i = &mut v["compras"][0]["itens"][0];
        i["linha"] = json!(1);
        i["base"] = json!("medida");
        i["cotacao"] = json!("kg");
        let r = e.enviar(t, v);
        assert!(r.contains("Quanto pagou"), "{r}");
        let p = e.pendente();
        assert_eq!(p["pergunta"]["Preco"], json!([0, 0]));
        let i = &p["compras"][0]["itens"][0];
        assert_eq!(i["quantidade"], json!(2.5));
        assert_eq!(i["unidade"], "kg");
        assert!(i["preco"].is_null() && i["base"].is_null() && i["cotacao"].is_null());
        assert_eq!(e.saldo(), 0);
    });
}

#[test]
fn falha_e_conflito_preservam_compra_e_pendencia() {
    ambos(|e| {
        let t = "No Sul 2 kg de arroz por 10";
        e.enviar(t, nova(vec![item(t, "arroz", json!(2), "kg", json!(1000))]));
        let t = "No Sul 7 kg de costela";
        let mut v = nova(vec![item(t, "costela", json!(7), "kg", Value::Null)]);
        v["compras"][0]["alvo"] = json!(1);
        e.enviar(t, v);
        assert_eq!(e.saldo(), 1000);
        assert_eq!(e.pendente()["compras"][0]["itens"][0]["quantidade"], 7);
        let t = "foi 35 reais o quilo, de boi";
        let mut erro = completar(t);
        erro["duvida"] = json!("valor");
        e.bloquear(t, erro);
        e.bloquear(t, Value::Null);
        for (k, v) in [
            ("linha", json!(2)),
            ("preco", json!(3400)),
            ("produto", json!("costela de porco")),
            ("produto", json!("costela bovina Angus")),
            ("preco", json!("3500")),
        ] {
            let mut erro = completar(t);
            erro["compras"][0]["itens"][0][k] = v;
            e.bloquear(t, erro);
        }
        let outro = "o sal foi 35 o quilo";
        e.bloquear(outro, completar(outro));
        let r = e.enviar(t, completar(t));
        assert_eq!(e.saldo(), 25500, "{r}");
        assert!(
            r.contains("7 kg de costela bovina") && r.contains("245,00"),
            "{r}"
        );
    });
}

#[test]
fn mesmo_produto_em_lojas_distintas() {
    ambos(|e| {
        let t = "No Sul 1 kg de arroz por 5 e no Norte 2 kg de arroz";
        let mut v = nova(vec![item(
            "1 kg de arroz por 5",
            "arroz",
            json!(1),
            "kg",
            json!(500),
        )]);
        v["compras"].as_array_mut().unwrap().push(compra(
            json!("Norte"),
            vec![item("2 kg de arroz", "arroz", json!(2), "kg", Value::Null)],
        ));
        e.enviar(t, v);
        assert_eq!(e.pendente()["pergunta"]["Preco"], json!([1, 0]));
        let t = "no Sul o arroz foi 35 o quilo";
        e.bloquear(t, completar(t));
    });
}

#[test]
fn pergunta_nao_autoriza_outra_linha() {
    ambos(|e| {
        let t = "No Sul 1 kg de sal por 5 e 2 kg de arroz";
        e.enviar(
            t,
            nova(vec![
                item("1 kg de sal por 5", "sal", json!(1), "kg", json!(500)),
                item("2 kg de arroz", "arroz", json!(2), "kg", Value::Null),
            ]),
        );
        assert_eq!(e.pendente()["pergunta"]["Preco"], json!([0, 1]));
        let t = "o sal foi 35 o quilo";
        e.bloquear(t, completar(t));
        let t = "foi 35 o quilo";
        e.enviar(t, completar(t));
        assert_eq!(e.saldo(), 7500);
    });
}

#[test]
fn sem_referencia_duas_lojas_e_pergunta_unica() {
    ambos(|e| {
        let t = "No Sul 1 kg de sal por 5 e no Norte 2 kg de arroz";
        let mut v = nova(vec![item(
            "1 kg de sal por 5",
            "sal",
            json!(1),
            "kg",
            json!(500),
        )]);
        v["compras"].as_array_mut().unwrap().push(compra(
            json!("Norte"),
            vec![item("2 kg de arroz", "arroz", json!(2), "kg", Value::Null)],
        ));
        e.enviar(t, v);
        assert_eq!(e.pendente()["pergunta"]["Preco"], json!([1, 0]));
        let t = "foi 35 o quilo";
        let mut v = completar(t);
        v["compras"][0]["alvo"] = json!(1);
        e.bloquear(t, v);
        let r = e.enviar(t, completar(t));
        assert_eq!(e.saldo(), 7500, "{r}");
    });
}

#[test]
fn duas_lacunas_sem_alvo() {
    ambos(|e| {
        let t = "No Sul 1 kg de sal e 2 kg de arroz";
        e.enviar(
            t,
            nova(vec![
                item("1 kg de sal", "sal", json!(1), "kg", Value::Null),
                item("2 kg de arroz", "arroz", json!(2), "kg", Value::Null),
            ]),
        );
        let t = "foi 35 o quilo";
        e.bloquear(t, completar(t));
        assert_eq!(e.saldo(), 0);
    });
}
