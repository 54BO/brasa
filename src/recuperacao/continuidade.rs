use super::*;

impl Ensaio {
    fn local(&mut self, texto: &str) -> String {
        self.id += 1;
        comando(&mut self.db, 71, self.id, texto)
    }

    fn reiniciar(&mut self) {
        let mut outra = Connection::open_in_memory().unwrap();
        rusqlite::backup::Backup::new(&self.db, &mut outra)
            .unwrap()
            .step(-1)
            .unwrap();
        self.db = outra;
    }

    fn iniciar(&mut self, nome: &str, preco: Option<i64>) -> String {
        let mut t = format!("No Sul 2 kg de {nome}");
        if let Some(p) = preco {
            t += &format!(" a {}/kg", p / 100);
        }
        self.enviar(&t, nova(vec![item(&t, nome, json!(2), "kg", json!(preco))]))
    }
}

fn comando(db: &mut Connection, conta: i64, id: i64, t: &str) -> String {
    let data = "2026-12-21".parse().unwrap();
    let mut enviar =
        || receber(db, conta, id, data, 1797868800 + id, t, |_| panic!("{t}")).unwrap();
    let r = enviar();
    assert_eq!(enviar(), r);
    r
}

#[test]
fn dificuldades_reentrega_reinicio_e_progresso() {
    ambos(|e| {
        let p = e.iniciar("costela", None);
        let antes = estado(&e.db);
        let r = e.local("não sei");
        assert!(!r.contains("/cancelar"));
        e.reiniciar();
        e.local("/ultima");
        let r = e.local("não lembro");
        assert!(
            !r.contains(&p) && r.contains("/cancelar") && r.contains("total") && r.contains("kg"),
            "{r}"
        );
        assert_eq!(estado(&e.db), antes);
        assert!(e.local("35").contains("por tudo"));
        assert!(!e.local("não sei").contains("/cancelar"));
        assert!(e.local("por kg").contains("animal"));
        e.reiniciar();
        assert!(e.local("de boi").contains("bovina"));
        assert_eq!(e.saldo(), 7000);
    });
}

#[test]
fn erros_preservam_pergunta_e_oferecem_saida() {
    ambos(|e| {
        e.iniciar("arroz", None);
        let antes = estado(&e.db);
        let t = "35 o quilo, mas eram 3 kg";
        let r = e.enviar(t, Value::Null);
        assert!(r.contains("Nada foi alterado"));
        e.reiniciar();
        let r = e.enviar(t, json!({"acao":"inválida"}));
        assert!(
            r.contains("/cancelar") && r.contains("Nada foi alterado"),
            "{r}"
        );
        assert_eq!(estado(&e.db), antes);
        let mut v = completar(t);
        v["compras"][0]["itens"][0]["quantidade"] = json!(3);
        let r = e.enviar(t, v);
        assert!(r.contains("3 kg") && r.contains("105,00"), "{r}");
        assert_eq!(e.saldo(), 10500);
    });
}

#[test]
fn complemento_omitido_nao_vira_preco() {
    ambos(|e| {
        e.iniciar("arroz", None);
        for t in [
            "35 o quilo, mas falta o feijão",
            "35 o quilo, mas era outro produto",
            "35 o quilo, mas não anote",
            "35 o quilo, mas era no Norte",
            "35 o quilo, mas troque o arroz",
            "35 o quilo e mais o sal",
        ] {
            e.bloquear(t, completar(t));
        }
        assert!(e.local("35 no total").contains("Anotei"));
        assert_eq!(e.saldo(), 3500);
    });
}

#[test]
fn nao_fundir_outra_compra_plano_ou_orcamento() {
    ambos(|e| {
        e.iniciar("arroz", None);
        for t in [
            "Hoje comprei 2 kg de sal por 35",
            "levei 2 kg de sal por 35",
            "pretendo pagar 35 o quilo",
            "vou pagar 35 o quilo",
            "se fosse 35 o quilo",
            "talvez 35 o quilo",
            "orçamento de 35 o quilo",
            "paguei 35 o quilo e vendi depois",
        ] {
            e.bloquear(t, completar(t));
        }
        assert!(e.local("/cancelar").contains("Cancelei"));
        assert_eq!(e.saldo(), 0);
    });
}

#[test]
fn negacao_parcial_so_item_afirmado() {
    ambos(|e| {
        let t = "Não comprei sal, só levei 2 kg de arroz por 10 no Sul";
        for nome in ["sal", "arroz"] {
            let v = nova(vec![item(t, nome, json!(2), "kg", json!(1000))]);
            if nome == "sal" {
                e.bloquear(t, v);
            } else {
                assert!(e.enviar(t, v).starts_with("Anotei"));
            }
        }
        assert_eq!(e.saldo(), 1000);
        let t = "Não comprei sal, só levei 2 kg de arroz por 10 no Sul e não comprei mais nada";
        e.bloquear(t, nova(vec![item(t, "arroz", json!(2), "kg", json!(1000))]));
    });
}

#[test]
fn nome_nao_e_texto_livre() {
    ambos(|e| {
        let p = e.iniciar("coxão", Some(3000));
        assert!(p.contains("nome completo"), "{p}");
        let estado_inicial = estado(&e.db);
        for t in [
            "vou comprar amanhã",
            "não quero anotar",
            "sim, mas é outro",
            "👍",
            "boa tarde",
        ] {
            e.local(t);
            assert_eq!(estado(&e.db), estado_inicial, "{t}");
        }
        assert!(e.local("coxão mole").starts_with("Anotei"));
        assert_eq!(e.saldo(), 6000);
    });
}

#[test]
fn grafia_composta_e_aprendizado() {
    ambos(|e| {
        assert!(e.iniciar("picnha", Some(3000)).contains("Quis dizer"));
        let antes = estado(&e.db);
        for t in [
            "não, quis dizer maminha, mas não anota",
            "sim, mas eram 4 kg e mais algo",
        ] {
            e.local(t);
            assert_eq!(estado(&e.db), antes);
        }
        assert!(e.local("sim, mas foram 3kg").contains("3 kg de picanha"));
        assert_eq!(e.saldo(), 9000);
    });
}

#[test]
fn revisao_sem_aprovacao_por_exaustao() {
    ambos(|e| {
        for conta in [71, 72] {
            for nome in ["Mercado Bom", "Mercado Bomm"] {
                crate::locais::cadastrar(&e.db, conta, nome, nome).unwrap();
            }
            assert!(comando(&mut e.db, conta, 1, "/revisar").contains("agrupar"));
        }
        let antes = estado(&e.db);
        comando(&mut e.db, 71, 2, "sim, mas só ontem");
        e.reiniciar();
        let r = comando(&mut e.db, 71, 3, "👍");
        assert!(r.contains("/cancelar") && r.contains("não"));
        assert!(!comando(&mut e.db, 72, 2, "talvez").contains("/cancelar"));
        comando(&mut e.db, 71, 4, "sim 👍");
        assert_eq!(estado(&e.db), antes);
        assert!(comando(&mut e.db, 71, 5, "/cancelar").contains("cancelada"));
        assert!(comando(&mut e.db, 72, 3, "sim").contains("Agrupei"));
        assert!(comando(&mut e.db, 71, 6, "/revisar").contains("agrupar"));
        assert!(!comando(&mut e.db, 71, 7, "talvez").contains("/cancelar"));
    });
}

#[test]
fn duplicidade_nao_aceita_ressalva_nem_emoji() {
    ambos(|e| {
        e.iniciar("arroz", Some(500));
        assert!(e.iniciar("arroz", Some(500)).contains("outra compra"));
        let antes = estado(&e.db);
        for t in ["sim, mas era outro valor", "👍", "sim 👍", "sim?"] {
            e.local(t);
            assert_eq!(estado(&e.db), antes);
        }
        e.local("não");
        assert_eq!(e.saldo(), 1000);
    });
}

#[test]
fn contexto_minimo_apos_tentativa_local() {
    ambos(|e| {
        let p = e.iniciar("arroz", None);
        let antes = estado(&e.db);
        let t = "35 o quilo, mas eram 3 kg";
        let r = receber(
            &mut e.db,
            71,
            2,
            "2026-12-21".parse().unwrap(),
            1797868802,
            t,
            |ctx| {
                assert_eq!(ctx["mensagem"], t);
                let c = &ctx["contexto"];
                assert_eq!(c["pergunta"], p);
                let i = &c["rascunho"][0]["itens"][0];
                assert_eq!(i["quantidade"], 2);
                assert_eq!(i["linha"], 1);
                assert!(i.get("preco").is_none());
                for campo in [
                    "conta",
                    "envio",
                    "assinatura",
                    "grupo",
                    "calculo",
                    "versao",
                    "originais",
                    "mensagem_origem",
                    "trecho",
                    "termos",
                    "subtotal_informado",
                ] {
                    assert!(!ctx.to_string().contains(campo), "{campo}");
                }
                ler(e.http.as_ref(), ctx, Value::Null)
            },
        )
        .unwrap();
        assert!(r.contains("Nada foi alterado"));
        assert_eq!(estado(&e.db), antes);
    });
}

#[test]
fn grafia_qualificador_e_quantidade_anterior() {
    ambos(|e| {
        e.iniciar("picnha", Some(3000));
        let antes = estado(&e.db);
        e.local("isso aí, mas era um quilo e meio e não três");
        assert_eq!(estado(&e.db), antes);
        let r = e.local("isso aí, mas era um quilo e meio e não dois");
        assert!(r.contains("1,5 kg de picanha") && e.saldo() == 4500, "{r}");
        e.iniciar("fraldnha", Some(2500));
        assert!(e.local("sim, mas é Angus").contains("fraldinha Angus"));
        assert_eq!(e.saldo(), 9500);
    });
}

#[test]
fn base_composta_precisa_de_evidencia() {
    ambos(|e| {
        e.iniciar("picanha", None);
        e.local("80");
        for (t, base) in [
            ("Eram 2,5 kg", "medida"),
            ("Era o quilo, mas foram 2,5 kg", "item"),
            ("Era tudo, mas foram 2,5 kg", "medida"),
            ("Era o quilo, mas foram 2,5 kg", "medida"),
        ] {
            let mut v = completar(t);
            let i = &mut v["compras"][0]["itens"][0];
            i["preco"] = Value::Null;
            i["quantidade"] = json!(2.5);
            i["base"] = json!(base);
            if base == "medida" {
                i["cotacao"] = json!("kg");
            }
            if t.starts_with("Era o quilo") && base == "medida" {
                let r = e.enviar(t, v);
                assert!(r.contains("2,5 kg de picanha") && e.saldo() == 20000, "{r}");
            } else {
                e.bloquear(t, v);
            }
        }
    });
}

#[test]
fn quantidade_sem_base_conserva_valor_e_recalcula_pergunta() {
    ambos(|e| {
        e.iniciar("arroz", None);
        e.local("80");
        let t = "eram 3 kg";
        let mut v = completar(t);
        v["compras"][0]["itens"][0]["preco"] = Value::Null;
        let r = e.enviar(t, v);
        assert!(r.contains("80,00") && r.contains("tudo"), "{r}");
        assert_eq!(e.pendente()["compras"][0]["itens"][0]["quantidade"], 3);
        e.local("o quilo");
        assert_eq!(e.saldo(), 24000);
    });
}

#[test]
fn precificacao_nunca_ignora_outra_linha() {
    ambos(|e| {
        e.iniciar("arroz", None);
        for t in [
            "sal 2 kg por 35",
            "35 o quilo e o feijão também",
            "35 o quilo, só que era frango",
            "35 o quilo, mas eram 3 kg de sal",
        ] {
            e.bloquear(t, completar(t));
        }
    });
}

fn lote(e: &mut Ensaio) {
    let a = "2 kg de arroz por 10";
    let b = "1 kg de sal por 5";
    let c = "2 kg de frango por 30";
    let mut v = nova(vec![
        item(a, "arroz", json!(2), "kg", json!(1000)),
        item(b, "sal", json!(1), "kg", json!(500)),
    ]);
    v["compras"].as_array_mut().unwrap().push(compra(
        json!("Norte"),
        vec![item(c, "frango", json!(2), "kg", json!(3000))],
    ));
    let r = e.enviar(&format!("No Sul {a} e {b} e no Norte {c}"), v);
    assert!(r.contains("45,00") && e.saldo() == 4500, "{r}");
}

#[test]
fn consultas_locais_nao_consomem_pendencia() {
    ambos(|e| {
        lote(e);
        let antes = estado(&e.db);
        for (t, valor) in [
            ("Quanto ficou no Sul?", "15,00"),
            ("Quanto deu só o sal?", "5,00"),
            ("quanto deu?", "45,00"),
            ("e o segundo?", "5,00"),
        ] {
            let r = e.local(t);
            assert!(r.contains(valor) && r.contains("salva"), "{r}");
        }
        assert!(comando(&mut e.db, 72, 2, "quanto deu?").contains("não há compras"));
        assert!(
            e.local("quanto gastei nos últimos seis meses?")
                .contains("última")
        );
        assert_eq!(estado(&e.db), antes);
        e.iniciar("sal", None);
        let antes = estado(&e.db);
        assert!(e.local("quanto deu só o sal?").contains("rascunho"));
        assert!(e.local("quanto na última compra salva?").contains("45,00"));
        assert_eq!(estado(&e.db), antes);
        e.local("10 total");
        assert_eq!(e.saldo(), 5500);
    });
}

#[test]
fn consulta_ambigua_ou_alheia_nao_escolhe() {
    ambos(|e| {
        let a = "1 kg de picanha Angus a 70/kg";
        let b = "2 kg de picanha Hereford a 80/kg";
        e.enviar(
            &format!("No Sul {a} e {b}"),
            nova(vec![
                item(a, "picanha Angus", json!(1), "kg", json!(7000)),
                item(b, "picanha Hereford", json!(2), "kg", json!(8000)),
            ]),
        );
        assert_eq!(e.saldo(), 23000);
        let antes = estado(&e.db);
        for t in [
            "quanto deu só a picanha?",
            "quanto no Norte?",
            "quanto outro cliente pagou?",
            "quanto deu e troca o segundo por sal?",
        ] {
            assert!(!e.local(t).contains("R$"), "{t}");
        }
        assert!(e.local("e o segundo?").contains("160,00"));
        assert!(e.local("quanto foi só a picanha Angus?").contains("70,00"));
        assert_eq!(estado(&e.db), antes);
    });
}

fn editar(t: &str, operacao: &str, linha: usize, nome: Value) -> Value {
    let mut v = completar(t);
    v["acao"] = json!("corrigir");
    let i = &mut v["compras"][0]["itens"][0];
    i["preco"] = Value::Null;
    i["produto"] = nome;
    i["operacao"] = json!(operacao);
    i["linha"] = json!(linha);
    v
}

#[test]
fn retomar_troca_em_outra_linha_exige_novo_sim() {
    ambos(|e| {
        let a = "2 kg de arroz por 10";
        let b = "1 kg de sal por 5";
        e.enviar(
            &format!("No Sul {a} e {b}"),
            nova(vec![
                item(a, "arroz", json!(2), "kg", json!(1000)),
                item(b, "sal", json!(1), "kg", json!(500)),
            ]),
        );
        let t = "troca o primeiro por feijão";
        let r = e.enviar(t, editar(t, "trocar", 1, json!("feijão")));
        assert!(
            r.contains("Trocar arroz por feijão") && r.contains("15,00"),
            "{r}"
        );
        let r = e.local("sim, mas troca só o segundo");
        assert!(
            r.contains("Trocar sal por feijão") && r.contains("Confirma"),
            "{r}"
        );
        e.reiniciar();
        e.local("👍");
        let r = e.local("/ultima");
        assert!(r.contains("arroz") && r.contains("sal") && !r.contains("feijão"));
        let r = e.local("sim");
        assert!(
            r.contains("Corrigi") && r.contains("2 kg de arroz") && r.contains("1 kg de feijão"),
            "{r}"
        );
        assert_eq!(e.saldo(), 1500);
    });
}

#[test]
fn remocao_previa_revisao_e_cancelamento() {
    ambos(|e| {
        lote(e);
        let t = "no Sul remover o segundo";
        let v = editar(t, "remover", 2, Value::Null);
        let antes = estado(&e.db);
        let r = e.enviar(t, v.clone());
        assert!(r.contains("Remover sal") && r.contains("40,00"), "{r}");
        for t in ["sim, mas o primeiro", "👍", "sim 👍"] {
            e.local(t);
            assert_eq!(e.saldo(), 4500);
        }
        e.local("não");
        assert_eq!(estado(&e.db), antes);
        e.enviar(t, v);
        e.db.execute("UPDATE origens SET revisao=revisao+1 WHERE compra_id=2", [])
            .unwrap();
        let antes = estado(&e.db);
        assert!(!e.local("sim").contains("Corrigi"));
        assert_eq!(estado(&e.db), antes);
        assert!(e.local("/cancelar").contains("Cancelei"));
    });
}

#[test]
fn mover_entre_lojas_so_apos_confirmar() {
    ambos(|e| {
        lote(e);
        let antes = estado(&e.db);
        for t in [
            "mover o sal do Sul para o Oeste",
            "mover o frango do Norte para o Sul",
            "mover o sal do Norte para o Sul",
            "mover o sal do Sul para o Norte e o arroz também",
            "mover o sal do Sul para o Norte?",
            "mover o sal do Sul para o Sul",
        ] {
            e.local(t);
            assert_eq!(estado(&e.db), antes);
        }
        let t = "mover o sal do Sul para o Norte";
        let p = e.local(t);
        assert!(
            p.contains("Mover sal")
                && p.contains("35,00")
                && p.contains("10,00")
                && p.contains("Confirma"),
            "{p}"
        );
        e.local("sim, mas o arroz também");
        e.local("👍");
        assert_eq!(estado(&e.db)["compras"], antes["compras"]);
        e.local("/cancelar");
        assert_eq!(estado(&e.db), antes);
        e.local(t);
        e.reiniciar();
        assert!(e.local("/ultima").contains("15,00"));
        assert!(e.local("sim").starts_with("Corrigi"));
        assert_eq!(e.saldo(), 4500);
        assert!(e.local("quanto no Sul?").contains("10,00"));
        assert!(e.local("quanto no Norte?").contains("35,00"));
        let contagens: (i64, i64, i64, i64) =
            e.db.query_row(
                "select count(*),count(distinct grupo),count(distinct mensagem_origem),
             sum(produto='sal' and estabelecimento='Norte' and linha=2 and mensagem_origem=1)
             from itens_comprados where conta=71",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .unwrap();
        assert_eq!(contagens, (3, 1, 1, 1));
    });
}

#[test]
fn mover_respeita_total_de_loja_data_e_rollback() {
    ambos(|e| {
        lote(e);
        let t = "mover o sal do Sul para o Norte";
        for (campo, valor) in [("total_informado", "1500"), ("data", "'2026-12-20'")] {
            let original: String =
                e.db.query_row("select dados from compras where id=1", [], |r| r.get(0))
                    .unwrap();
            e.db.execute(
                &format!("update compras set dados=json_set(dados,'$.{campo}',{valor}) where id=1"),
                [],
            )
            .unwrap();
            let antes = estado(&e.db);
            assert!(!e.local(t).contains("Confirma"));
            assert_eq!(estado(&e.db), antes);
            e.db.execute("update compras set dados=? where id=1", [original])
                .unwrap();
        }
        e.local(t);
        let antes = estado(&e.db);
        e.db.execute_batch("CREATE TRIGGER falha BEFORE UPDATE ON compras WHEN OLD.id=2 BEGIN SELECT RAISE(ABORT,'segunda'); END;").unwrap();
        let data = "2026-12-21".parse().unwrap();
        assert!(
            receber(
                &mut e.db,
                71,
                e.id + 1,
                data,
                1797868810,
                "sim",
                |_| panic!()
            )
            .is_err()
        );
        assert_eq!(estado(&e.db), antes);
        e.db.execute_batch("DROP TRIGGER falha").unwrap();
        assert!(e.local("sim").starts_with("Corrigi"));
        assert_eq!(e.saldo(), 4500);
    });
}

#[test]
fn edicao_multipla_nunca_aplica_parte() {
    ambos(|e| {
        let a = "2 kg de arroz a 5/kg";
        let b = "1 kg de sal por 5";
        let c = "2 kg de frango por 30";
        e.enviar(
            &format!("No Sul {a}, {b} e {c}"),
            nova(vec![
                item(a, "arroz", json!(2), "kg", json!(500)),
                item(b, "sal", json!(1), "kg", json!(500)),
                item(c, "frango", json!(2), "kg", json!(3000)),
            ]),
        );
        assert_eq!(e.saldo(), 4500);
        let t = "remover o segundo e o primeiro eram 3 kg";
        let mut v = editar("remover o segundo", "remover", 2, Value::Null);
        let mut i = completar("o primeiro eram 3 kg")["compras"][0]["itens"][0].take();
        i["preco"] = Value::Null;
        i["linha"] = json!(1);
        i["quantidade"] = json!(3);
        v["compras"][0]["itens"]
            .as_array_mut()
            .unwrap()
            .insert(0, i);
        let mut conflito = v.clone();
        conflito["compras"][0]["itens"][0]["linha"] = json!(3);
        e.bloquear(t, conflito);
        let antes = estado(&e.db);
        let r = e.enviar(t, v);
        assert!(
            r.contains("Remover sal") && r.contains("3 kg de arroz") && r.contains("45,00"),
            "{r}"
        );
        assert_eq!(estado(&e.db)["compras"], antes["compras"]);
        e.local("👍");
        assert!(e.local("sim").starts_with("Corrigi"));
        assert_eq!(e.saldo(), 4500);
        let linhas:String = e.db.query_row("select group_concat(linha || ':' || produto || ':' || subtotal_centavos, ',') from (select * from itens_comprados order by linha)",[],|r|r.get(0)).unwrap();
        assert_eq!(linhas, "1:arroz:1500,3:frango:3000");
    });
}

#[test]
fn troca_omitida_nao_autoriza_edicao_de_quantidade() {
    ambos(|e| {
        e.iniciar("arroz", Some(500));
        let t = "trocar por 3 kg de feijão";
        let mut v = editar(t, "trocar", 1, Value::Null);
        v["compras"][0]["itens"][0]["quantidade"] = json!(3);
        e.bloquear(t, v);
        let t = "trocar por feijão, eram 3 kg";
        for op in [json!("trocar"), Value::Null] {
            let mut v = editar(t, "trocar", 1, Value::Null);
            v["compras"][0]["itens"][0]["operacao"] = op;
            e.bloquear(t, v);
        }
    });
}

#[test]
fn aprovacao_parcial_sem_contexto_nao_muda_rascunho() {
    ambos(|e| {
        e.iniciar("arroz", None);
        let t = "sim, mas eram 3 kg";
        let mut v = completar(t);
        v["compras"][0]["itens"][0]["preco"] = Value::Null;
        e.bloquear(t, v);
        let t = "35 o quilo, mas eram 3 kg";
        let mut v = completar(t);
        v["compras"][0]["itens"][0]["quantidade"] = json!(3);
        assert!(e.enviar(t, v).contains("105,00"));
    });
}

#[test]
fn privacidade_contexto_limita_conta_e_grupo() {
    ambos(|e| {
        let data = "2026-12-21".parse().unwrap();
        for (conta, loja) in [(71, "Antiga"), (72, "Sentinela"), (73, "Vizinha")] {
            let t = format!("No {loja} 1 kg de sal por 5");
            let mut v = nova(vec![item(&t, "sal", json!(1), "kg", json!(500))]);
            v["compras"][0]["local"] = json!(loja);
            let r = receber(&mut e.db, conta, 1, data, 1797868801, &t, |ctx| {
                ler(e.http.as_ref(), ctx, v)
            })
            .unwrap();
            assert!(r.starts_with("Anotei"), "{r}");
        }
        e.id = 1;
        e.iniciar("arroz", None);
        let t = "foi 35 o quilo";
        let r = receber(&mut e.db, 71, 3, data, 1797868803, t, |ctx| {
            for s in [
                "Antiga",
                "Sentinela",
                "Vizinha",
                "ultima",
                "mensagem_origem",
                "apelidos",
                "assinatura",
                "versao",
            ] {
                assert!(!ctx.to_string().contains(s));
            }
            assert_eq!(
                ctx["contexto"]["rascunho"][0]["itens"][0]["produto"],
                "arroz"
            );
            ler(e.http.as_ref(), ctx, completar(t))
        })
        .unwrap();
        assert!(r.contains("70,00"));
        for (conta, loja) in [(71, "Sul"), (72, "Sentinela"), (73, "Vizinha")] {
            let r = comando(&mut e.db, conta, 4, "/ultima");
            assert!(r.contains(loja), "{r}");
        }
    });
}

#[test]
fn restauracao_da_dificuldade_e_reentrega() {
    let dir = std::env::temp_dir().join(format!(
        "continuidade-{}-{}",
        std::process::id(),
        chrono::Utc::now().timestamp_micros()
    ));
    std::fs::create_dir(&dir).unwrap();
    let arquivo = dir.join("ensaio.sqlite");
    let copia = dir.join("copia.sqlite");
    let mut db = abrir(arquivo.to_str().unwrap()).unwrap();
    let t = "No Sul 2 kg de arroz";
    let v = nova(vec![item(t, "arroz", json!(2), "kg", Value::Null)]);
    receber(
        &mut db,
        71,
        1,
        "2026-12-21".parse().unwrap(),
        1797868801,
        t,
        |_| Ok(serde_json::from_value(v)?),
    )
    .unwrap();
    let antes = estado(&db);
    let r = comando(&mut db, 71, 2, "não sei");
    db.backup("main", &copia, None).unwrap();
    drop(db);
    let destino = dir.join("restaurado.sqlite");
    let mut nova = Connection::open(&destino).unwrap();
    nova.restore("main", &copia, None::<fn(rusqlite::backup::Progress)>)
        .unwrap();
    drop(nova);
    let mut db = abrir(destino.to_str().unwrap()).unwrap();
    assert_eq!(comando(&mut db, 71, 2, "não sei"), r);
    assert!(comando(&mut db, 71, 3, "não lembro").contains("/cancelar"));
    assert_eq!(estado(&db), antes);
    assert!(comando(&mut db, 71, 4, "10 por kg").contains("20,00"));
    assert_eq!(
        db.query_row("pragma integrity_check", [], |r| r.get::<_, String>(0))
            .unwrap(),
        "ok"
    );
    assert_eq!(
        db.query_row("select count(*) from pragma_foreign_key_check", [], |r| r
            .get::<_, i64>(
            0
        ))
        .unwrap(),
        0
    );
    drop(db);
    std::fs::remove_dir_all(dir).unwrap();
}
