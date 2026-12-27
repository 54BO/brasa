use anyhow::{Result, ensure};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use serde_json::Number;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(try_from = "Number", into = "Number")]
pub struct Quantidade(pub i64);

pub fn decimal(s: &str, casas: u32) -> Option<i64> {
    let (a, b) = s.split_once(['.', ',']).unwrap_or((s, ""));
    if a.is_empty()
        || b.len() > casas as usize
        || !a.bytes().chain(b.bytes()).all(|c| c.is_ascii_digit())
    {
        return None;
    }
    let fracao = if b.is_empty() {
        0
    } else {
        b.parse::<i64>().ok()?
    };
    a.parse::<i64>()
        .ok()?
        .checked_mul(10_i64.checked_pow(casas)?)?
        .checked_add(fracao.checked_mul(10_i64.checked_pow(casas - b.len() as u32)?)?)
}
impl TryFrom<Number> for Quantidade {
    type Error = &'static str;
    fn try_from(n: Number) -> Result<Self, Self::Error> {
        decimal(&n.to_string(), 3)
            .map(Self)
            .ok_or("Quantidade: use até três casas decimais")
    }
}
impl From<Quantidade> for Number {
    fn from(q: Quantidade) -> Self {
        numero(q.0 as i128, 3).parse().unwrap()
    }
}
fn numero(n: i128, casas: usize) -> String {
    let d = 10_i128.pow(casas as u32);
    format!("{}.{:0casas$}", n / d, n % d)
        .trim_end_matches('0')
        .trim_end_matches('.')
        .into()
}
pub fn reais(c: i64) -> String {
    let mut s = (c / 100).to_string();
    let len = s.len();
    for i in 1..=(len - 1) / 3 {
        s.insert(len - 3 * i, '.')
    }
    format!("R$ {s},{:02}", c % 100)
}
#[derive(Clone, Default, Serialize, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Compra {
    pub local: Option<String>,
    pub data: Option<NaiveDate>,
    pub total_informado: Option<i64>,
    pub itens: Vec<Item>,
    pub alvo: Option<usize>,
    #[serde(default)]
    pub versao: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub evidencia_total: Option<String>,
}
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Base {
    Unidade,
    Item,
    Medida,
    Incerta,
}

#[derive(Clone, Default, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Item {
    pub linha: Option<usize>,
    pub produto: Option<String>,
    pub quantidade: Option<Quantidade>,
    pub unidade: Option<String>,
    pub preco: Option<i64>,
    pub base: Option<Base>,
    pub conteudo: Option<Quantidade>,
    #[serde(alias = "unidade_conteudo")]
    pub medida: Option<String>,
    pub cotacao: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trecho: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operacao: Option<String>,
    // Declaração independente da cotação, só durante a conferência do lote.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtotal_informado: Option<i64>,
    pub calculo: Option<Calculo>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Calculo {
    pub subtotal: i64,
    pub comparavel: Number,
    pub unidade: String,
    pub custo: i64,
    pub aproximado: bool,
    pub comercial: i64,
    pub aproximado_comercial: bool,
}
pub fn unidade(s: &str) -> String {
    match s.trim().to_lowercase().as_str() {
        "k" | "kg" | "kgs" | "quilo" | "quilos" | "kilo" | "kilos" => "kg",
        "g" | "gramas" | "grama" => "g",
        "ml" | "mililitros" => "ml",
        "l" | "litro" | "litros" => "L",
        "pct" | "pcts" | "pacotes" | "pacote" => "pacote",
        "saco" | "sacos" => "saco",
        "garrafa" | "garrafas" => "garrafa",
        "lata" | "latas" => "lata",
        "caixa" | "caixas" => "caixa",
        "peça" | "peças" | "peca" | "pecas" => "peça",
        "unidade" | "unidades" | "un" => "unidade",
        "duzia" | "duzias" | "dúzia" | "dúzias" => "dúzia",
        _ => s.trim(),
    }
    .into()
}
fn escala(u: &str) -> (&str, i128) {
    match u {
        "g" => ("kg", 1),
        "ml" => ("L", 1),
        _ => (u, 1000),
    }
}
fn arredondar(n: i128, d: i128) -> Option<i64> {
    n.checked_add(d / 2)?.checked_div(d)?.try_into().ok()
}
impl Item {
    // q em milésimos comerciais; volume em bilionésimos de kg, L ou unidade.
    pub fn calcular(&self) -> Option<Calculo> {
        let q = i128::from(self.quantidade?.0);
        let p = i128::from(self.preco?);
        let u = self.unidade.as_deref()?;
        let (medida, fator) = escala(self.medida.as_deref().unwrap_or(u));
        let volume = q
            .checked_mul(self.conteudo.unwrap_or(Quantidade(1000)).0.into())?
            .checked_mul(fator)?;
        if q <= 0 || volume <= 0 || p <= 0 {
            return None;
        }
        let (n, d) = match self.base? {
            Base::Item => (p, 1),
            Base::Unidade => (p.checked_mul(q)?, 1000),
            Base::Medida => {
                let (den, f) = escala(self.cotacao.as_deref()?);
                if den != medida {
                    return None;
                }
                (p.checked_mul(volume)?, 1_000_000 * f)
            }
            Base::Incerta => return None,
        };
        let custo = n.checked_mul(1_000_000_000)?;
        let comercial = n.checked_mul(1000)?;
        let dc = d.checked_mul(q)?;
        let dm = d.checked_mul(volume)?;
        Some(Calculo {
            subtotal: arredondar(n, d)?,
            comparavel: numero(volume, 9).parse().ok()?,
            unidade: medida.into(),
            custo: arredondar(custo, dm)?,
            aproximado: custo % dm != 0,
            comercial: arredondar(comercial, dc)?,
            aproximado_comercial: comercial % dc != 0,
        })
    }
    pub fn nome(&self) -> &str {
        self.produto.as_deref().unwrap_or("produto")
    }
}
pub const MAX: i64 = 1_000_000_000;
impl Compra {
    pub fn validar(&mut self, hoje: NaiveDate) -> Result<()> {
        ensure!((1..=12).contains(&self.itens.len()) && *self.data.get_or_insert(hoje) <= hoje);
        let valor = |p: Option<i64>| p.is_none_or(|v| (1..=MAX).contains(&v));
        let texto = |x: &Option<String>, max| {
            x.as_ref().is_none_or(|s| {
                !s.trim().is_empty() && s.chars().count() <= max && !s.chars().any(char::is_control)
            })
        };
        ensure!(valor(self.total_informado) && texto(&self.local, 80));
        for i in &mut self.itens {
            ensure!(texto(&i.produto, 70) && valor(i.preco) && valor(i.subtotal_informado));
            for u in [&mut i.unidade, &mut i.medida, &mut i.cotacao] {
                ensure!(texto(u, 18));
                if let Some(s) = u {
                    *s = unidade(s)
                }
            }
            for q in [i.quantidade, i.conteudo].into_iter().flatten() {
                ensure!((1..=100_000_000).contains(&q.0))
            }
            ensure!(i.medida.is_some() == i.conteudo.is_some());
            if let Some(m) = &i.medida {
                ensure!(
                    matches!(m.as_str(), "kg" | "g" | "ml" | "L")
                        && !matches!(i.unidade.as_deref(), Some("kg" | "g" | "ml" | "L"))
                )
            }
            i.calculo = i.calcular();
            if i.preco.is_some()
                && i.quantidade.is_some()
                && i.unidade.is_some()
                && matches!(i.base, Some(Base::Item | Base::Unidade | Base::Medida))
            {
                ensure!(i.calculo.as_ref().is_some_and(|c| valor(Some(c.subtotal))))
            }
        }
        Ok(())
    }
    // Após validar: no máximo 12 subtotais positivos limitados por MAX no lote.
    pub fn total(&self) -> i64 {
        self.itens
            .iter()
            .filter_map(|i| i.calculo.as_ref().map(|c| c.subtotal))
            .sum()
    }
    pub fn resumo(&self) -> String {
        let mut s = format!(
            "{} · {}",
            self.local.as_deref().unwrap_or("?"),
            self.data
                .map(|d| d.format("%d/%m/%Y").to_string())
                .unwrap_or_default()
        );
        let custo = |p, a| format!("{}{}", if a { "≈ " } else { "" }, reais(p));
        for i in &self.itens {
            let Some(c) = &i.calculo else { continue };
            let u = i.unidade.as_deref().unwrap_or("?");
            let q = |v: Quantidade| numero(v.0.into(), 3).replace('.', ",");
            let quantidade = i.quantidade.unwrap();
            let plural = if quantidade.0 != 1000
                && matches!(
                    u,
                    "pacote" | "saco" | "garrafa" | "lata" | "caixa" | "peça" | "unidade"
                ) {
                "s"
            } else {
                ""
            };
            s += &format!("\n{} {u}{plural} de {}", q(quantidade), i.nome());
            let mut taxas = String::new();
            if let Some(v) = i.conteudo {
                let medida = i.medida.as_deref().unwrap_or("?");
                if quantidade.0 == 1000 {
                    s += &format!(" ({} {medida})", q(v));
                } else {
                    s += &format!(
                        " ({} {medida} cada, {} {})",
                        q(v),
                        c.comparavel.to_string().replace('.', ","),
                        c.unidade
                    );
                }
                taxas = format!("{}/{u} · ", custo(c.comercial, c.aproximado_comercial));
            }
            s += &format!(
                " · {} ({taxas}{}/{})",
                reais(c.subtotal),
                custo(c.custo, c.aproximado),
                c.unidade
            );
        }
        if self.itens.len() > 1 {
            s += &format!("\nTotal: {}", reais(self.total()))
        }
        s
    }
}
