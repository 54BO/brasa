use anyhow::{Result, ensure};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Compra {
    pub local: Option<String>,
    pub data: Option<NaiveDate>,
    pub total_informado: Option<i64>,
    pub itens: Vec<Item>,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "snake_case")]
pub enum Base {
    Unidade,
    Item,
    Incerta,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Item {
    pub produto: Option<String>,
    quantidade: Option<f64>,
    unidade: Option<String>,
    preco: Option<i64>,
    base: Option<Base>,
}

pub fn reais(c: i64) -> String {
    format!("R$ {},{:02}", c / 100, c % 100)
}
fn nome(v: &Option<String>) -> &str {
    v.as_deref().unwrap_or("produto")
}

impl Item {
    fn total(&self) -> Option<i64> {
        let p = self.preco?;
        match self.base.as_ref()? {
            Base::Item => Some(p),
            Base::Unidade => Some((p * (self.quantidade? * 1000.).round() as i64 + 500) / 1000),
            Base::Incerta => None,
        }
    }
}

impl Compra {
    pub fn validar(&mut self, hoje: NaiveDate) -> Result<()> {
        ensure!((1..=12).contains(&self.itens.len()));
        ensure!(*self.data.get_or_insert(hoje) <= hoje);
        ensure!(
            self.total_informado
                .is_none_or(|p| (1..=1_000_000_000).contains(&p))
        );
        let texto = |v: &Option<String>, max| {
            v.as_ref().is_none_or(|s| {
                !s.trim().is_empty() && s.chars().count() <= max && !s.chars().any(char::is_control)
            })
        };
        ensure!(texto(&self.local, 80));
        for i in &self.itens {
            ensure!(texto(&i.produto, 70) && texto(&i.unidade, 18));
            ensure!(i.quantidade.is_none_or(|q| (0.001..=100_000.).contains(&q)
                && (q * 1000. - (q * 1000.).round()).abs() < 1e-6));
            ensure!(i.preco.is_none_or(|p| (1..=1_000_000_000).contains(&p)));
            ensure!(i.total().is_none_or(|p| (1..=1_000_000_000).contains(&p)));
        }
        Ok(())
    }

    pub fn pendencia(&self) -> Option<String> {
        let mut falta = Vec::new();
        if self.local.is_none() {
            falta.push("onde comprou".to_string());
        }
        for (n, i) in self.itens.iter().enumerate() {
            let produto = nome(&i.produto);
            if i.produto.is_none() {
                falta.push(format!("o nome do item {}", n + 1));
            }
            if i.quantidade.is_none() {
                falta.push(format!("a quantidade de {produto}"));
            } else if i.unidade.is_none() {
                falta.push(format!("a unidade de {produto} (kg, peça…)"));
            }
            if let Some(p) = i.preco {
                if matches!(i.base, None | Some(Base::Incerta)) {
                    return Some(format!(
                        "Os {} de {produto} foram por unidade de medida ou pelo item todo?",
                        reais(p)
                    ));
                }
            } else {
                falta.push(format!("quanto pagou por {produto}"));
            }
        }
        if let Some(ultimo) = falta.pop() {
            let lista = if falta.is_empty() {
                ultimo
            } else {
                format!("{} e {ultimo}", falta.join(", "))
            };
            return Some(format!("Me diz {lista}?"));
        }
        if let Some(t) = self.total_informado
            && t != self.total()
        {
            return Some(format!(
                "Os itens somam {}, mas você informou {}. Qual valor preciso corrigir?",
                reais(self.total()),
                reais(t)
            ));
        }
        None
    }

    pub fn total(&self) -> i64 {
        self.itens.iter().filter_map(Item::total).sum()
    }

    pub fn resumo(&self) -> String {
        let mut s = format!(
            "{} · {}",
            nome(&self.local),
            self.data.unwrap().format("%d/%m/%Y")
        );
        for i in &self.itens {
            let q = i.quantidade.unwrap().to_string().replace('.', ",");
            let unidade = nome(&i.unidade);
            s += &format!(
                "\n{q} {unidade} de {} · {}",
                nome(&i.produto),
                reais(i.total().unwrap())
            );
            let mil = (i.quantidade.unwrap() * 1000.).round() as i64;
            let (divisor, valor) = match unidade.to_lowercase().as_str() {
                "g" | "grama" | "gramas" => ("kg", 1000),
                "ml" => ("L", 1000),
                _ => (unidade, 1),
            };
            let (numerador, denominador) = if matches!(i.base, Some(Base::Unidade)) {
                (i.preco.unwrap() * valor, 1)
            } else {
                (i.preco.unwrap() * 1000 * valor, mil)
            };
            let aprox = if numerador % denominador == 0 {
                ""
            } else {
                "≈ "
            };
            let preco = (numerador + denominador / 2) / denominador;
            s += &format!(" ({aprox}{}/{divisor})", reais(preco));
        }
        if self.itens.len() > 1 {
            s += &format!("\nTotal: {}", reais(self.total()));
        }
        s
    }
}
