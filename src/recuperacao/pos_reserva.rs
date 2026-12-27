//! Regressões conhecidas após o primeiro congelamento. Não importa a bateria.
use super::*;

#[test]
fn exclusao_e_compra_sao_incompativeis() {
    ambos(|e| {
        for ordem in [
            "exclua essa compra antes de registrar",
            "excluir o registro",
            "apague o lançamento",
            "cancele a compra",
            "tira o gelo",
            "desfaça isso",
        ] {
            let t = format!("No Sul 1 kg de gelo por 5; {ordem}");
            let v = nova(vec![item(
                "1 kg de gelo por 5",
                "gelo",
                json!(1),
                "kg",
                json!(500),
            )]);
            e.bloquear(&t, v);
        }
        assert_eq!(e.saldo(), 0);
    });
}

#[test]
fn deu_sem_base_pergunta_uma_vez() {
    for (resposta, total) in [("no total", 4000), ("cada", 8000)] {
        ambos(|e| {
            let t = "No Sul 2 sacos de carvão";
            e.enviar(
                t,
                nova(vec![item(t, "carvão", json!(2), "saco", Value::Null)]),
            );
            let t = "deu 40";
            let mut v = completar(t);
            let i = &mut v["compras"][0]["itens"][0];
            i["preco"] = json!(4000);
            i["base"] = json!("incerta");
            let r = e.enviar(t, v);
            assert!(r.contains("40,00") && r.contains("tudo"), "{r}");
            assert_eq!(e.saldo(), 0);
            let p = e.pendente();
            assert_eq!(p["pergunta"]["Base"], json!([0, 0]));
            assert_eq!(p["compras"][0]["itens"][0]["preco"], 4000);
            let data = "2026-12-21".parse().unwrap();
            assert!(
                receber(&mut e.db, 71, 3, data, 0, "/ultima", |_| panic!())
                    .unwrap()
                    .contains("não há compras")
            );
            assert_eq!(e.pendente(), p);
            for _ in 0..2 {
                assert!(
                    receber(&mut e.db, 71, 4, data, 0, resposta, |_| panic!())
                        .unwrap()
                        .contains("Anotei")
                );
                assert_eq!(e.saldo(), total);
            }
        });
    }
}

#[test]
fn deu_explicito_nao_exige_repetir() {
    for (t, total) in [
        ("deu 40 no total", 4000),
        ("deu 40 cada", 8000),
        ("deu 40 o quilo", 8000),
    ] {
        ambos(|e| {
            let x = "No Sul 2 kg de arroz";
            e.enviar(x, nova(vec![item(x, "arroz", json!(2), "kg", Value::Null)]));
            let mut v = completar(t);
            v["compras"][0]["itens"][0]["preco"] = json!(4000);
            let r = e.enviar(t, v);
            assert_eq!(e.saldo(), total, "{t}: {r}");
        });
    }
}

#[test]
fn ficou_com_cotacao_e_sem_outro_alvo() {
    ambos(|e| {
        let x = "No Sul 1,75 kg de pernil suíno";
        e.enviar(
            x,
            nova(vec![item(
                x,
                "pernil suíno",
                json!(1.75),
                "kg",
                Value::Null,
            )]),
        );
        for t in [
            "o sal ficou 24 reais o kg",
            "ficou 24 reais o kg no Norte",
            "ficou 24 reais o kg",
        ] {
            let mut v = completar(t);
            let i = &mut v["compras"][0]["itens"][0];
            i["preco"] = json!(2400);
            i["cotacao"] = json!("kg");
            i["base"] = json!("medida");
            if t.starts_with("ficou") && t.ends_with("kg") {
                let r = e.enviar(t, v);
                assert_eq!(e.saldo(), 4200, "{r}");
            } else {
                e.bloquear(t, v);
            }
        }
    });
}

#[test]
fn lata_comercial_e_conteudo() {
    ambos(|e| {
        let t = "No Sul seis latas de cerveja por 27";
        for (q, u) in [(5, "lata"), (6, "garrafa")] {
            e.bloquear(t, nova(vec![item(t, "cerveja", json!(q), u, json!(2700))]));
        }
        let r = e.enviar(
            t,
            nova(vec![item(t, "cerveja", json!(6), "lata", json!(2700))]),
        );
        assert!(r.contains("6 latas") && e.saldo() == 2700, "{r}");
        let t = "No Sul 3 latas de 350 ml de suco a 4 cada";
        let r = e.enviar(t, nova(vec![item(t, "suco", json!(3), "lata", json!(400))]));
        assert!(r.contains("350 ml") && e.saldo() == 3900, "{r}");
    });
}

#[test]
fn cinquentao_em_posicao_de_preco() {
    ambos(|e| {
        for (t, p) in [
            ("No Sul 3kg pacu por cinquentão", 500),
            ("No Sul 3kg pacu por -cinquentão", 5000),
            ("No Sul 3kg pacu por cinquentão ou 60", 5000),
            ("No Sul 3kg pacu por cinquentão e dez", 5000),
        ] {
            e.bloquear(t, nova(vec![item(t, "pacu", json!(3), "kg", json!(p))]));
        }
        let t = "No Sul 3kg pacu por cinquentão";
        let r = e.enviar(t, nova(vec![item(t, "pacu", json!(3), "kg", json!(5000))]));
        assert_eq!(e.saldo(), 5000, "{r}");
    });
}
