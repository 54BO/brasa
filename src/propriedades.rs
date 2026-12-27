use crate::{compra::*, evidencia};
#[test]
fn referencia_racional() {
    for k in 1..=15000_i64 {
        let q = k * 371 % 98531 + 1;
        let p = k * 113 % 7369 + 1;
        let g = k * 7 % 1000 + 1;
        let (u, den) = if k % 2 == 0 { ("g", "kg") } else { ("ml", "L") };
        let mut i = Item {
            quantidade: Some(Quantidade(q)),
            preco: Some(p),
            unidade: Some("caixa".into()),
            medida: Some(u.into()),
            conteudo: Some(Quantidade(g * 1000)),
            base: Some(Base::Medida),
            cotacao: Some(den.into()),
            ..Default::default()
        };
        let (num, div) = match k % 5 {
            0 => {
                i.base = Some(Base::Item);
                i.cotacao = None;
                (p, 1)
            }
            1 => {
                i.base = Some(Base::Unidade);
                i.cotacao = None;
                (p * q, 1000)
            }
            _ => (q * p * g, 1000000),
        };
        let esperado = num / div + i64::from(2 * (num % div) >= div);
        assert_eq!(i.calcular().unwrap().subtotal, esperado);
        i.medida = Some(den.into());
        i.conteudo = Some(Quantidade(g));
        assert_eq!(i.calcular().unwrap().subtotal, esperado);
        i.base = Some(Base::Medida);
        i.cotacao = Some(if den == "kg" { "L" } else { "kg" }.into());
        assert!(i.calcular().is_none());
    }
    for n in [0, -1, i64::MAX] {
        assert!(
            Item {
                preco: Some(n),
                quantidade: Some(Quantidade(n)),
                unidade: Some("kg".into()),
                base: Some(Base::Unidade),
                ..Default::default()
            }
            .calcular()
            .is_none()
        )
    }
}
#[test]
fn variacoes() {
    for q in ["2kg", "dois quilos", "2 KG", "2,000 kgs", "2   kilo"] {
        for nome in ["picanha", "PICANHA", "picnha", "pIcanha"] {
            for p in [
                "80/kg",
                "80,00 o quilo",
                "preço por kg 80 reais",
                "80 pila por kg",
                "oitenta o quilo",
                "80 cada",
                "por 80 tudo",
                "por -80",
                "80,000/kg",
                "R$ 80 o KG",
                "por 80,00",
                "80 por quilo",
                "80",
                "80/KG?",
                "−80/kg",
                "80 reais o quilo",
            ] {
                let s = format!("{q} de {nome} {p}");
                let mut i = Item {
                    produto: Some(nome.into()),
                    preco: Some(8000),
                    ..Default::default()
                };
                let r = evidencia::conferir(&mut i, &s, true, None);
                if p.contains(['-', '−']) || p.contains("000") {
                    assert!(r.is_err(), "{s}");
                    continue;
                }
                r.unwrap();
                assert_eq!(i.quantidade, Some(Quantidade(2000)));
                assert_eq!(
                    i.calcular().map(|v| v.subtotal),
                    if p == "80" {
                        None
                    } else if p.starts_with("por") {
                        Some(8000)
                    } else {
                        Some(16000)
                    },
                    "{s}"
                );
            }
        }
    }
}
