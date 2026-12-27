use super::*;
use crate::ia::{Acao, Leitura};

// A convenção de milhar é do texto em português. Nunca reinterpretar o
// número JSON, uma quantia em reais ou uma medida em kg/L como milhar.
pub(super) fn quantidade_medida(s: &str, u: &str) -> Option<i64> {
    if matches!(u, "g" | "ml")
        && let Some((a, b)) = s.split_once('.')
        && (1..=3).contains(&a.len())
        && !a.starts_with('0')
        && b.len() == 3
        && a.bytes().chain(b.bytes()).all(|c| c.is_ascii_digit())
    {
        return decimal(&format!("{a}{b}"), 3);
    }
    decimal(s, 3)
}

fn equivalente(texto: &[String], trecho: &[String]) -> bool {
    texto.iter().zip(trecho).enumerate().all(|(n, (a, b))| {
        if a == b {
            return true;
        }
        if unidade(a) == unidade(b) {
            return n > 0
                && (decimal(&texto[n - 1], 3).is_some()
                    || extenso(&texto[n - 1]).is_some()
                    || matches!(
                        texto[n - 1].as_str(),
                        "por" | "/" | "o" | "a" | "meio" | "meia"
                    ));
        }
        if let Some(u) = texto.get(n + 1).map(|s| unidade(s))
            && (fisica(&u)
                || matches!(
                    u.as_str(),
                    "pacote" | "saco" | "peça" | "garrafa" | "lata" | "caixa" | "unidade" | "dúzia"
                ))
        {
            return quantidade_medida(a, &u).is_some_and(|q| quantidade_medida(b, &u) == Some(q));
        }
        dinheiro(a).is_some_and(|p| dinheiro(b) == Some(p))
    })
}

// Nenhum sinal ou palavra é descartado: só substituir uma sequência
// contígua por sua única fonte no texto da mensagem.
fn recuperar_trecho(v: &[String], trecho: &mut Option<String>) -> Result<()> {
    let Some(s) = trecho else { return Ok(()) };
    // Linha única é conferida no texto inteiro. O separador de lotes
    // continua exigindo um trecho por linha.
    if s.is_empty() {
        return Ok(());
    }
    let p = tokens(s);
    ensure!(!p.is_empty());
    if !v.windows(p.len()).any(|w| w == p) {
        let mut fontes = v.windows(p.len()).filter(|w| equivalente(w, &p));
        if let Some(original) = fontes.next() {
            ensure!(fontes.next().is_none());
            *s = original.join(" ");
        }
    }
    Ok(())
}

// Após o transporte estrito, antes de conferir valores. Posições em uma
// compra nova só podem repetir a numeração do próprio lote.
pub fn normalizar(l: &mut Leitura, texto: &str) -> Result<()> {
    let v = tokens(texto);
    ensure!(!v.iter().any(|s| matches!(s.as_str(), "-" | "−")));
    recuperar_trecho(&v, &mut l.evidencia_total)?;
    for (a, c) in l.compras.iter_mut().enumerate() {
        recuperar_trecho(&v, &mut c.evidencia_total)?;
        if l.acao == Acao::Nova {
            ensure!(c.alvo.is_none_or(|p| p == a + 1));
            c.alvo = None;
        }
        for (n, i) in c.itens.iter_mut().enumerate() {
            ensure!(i.subtotal_informado.is_none() && i.calculo.is_none());
            if l.acao == Acao::Nova {
                ensure!(i.operacao.is_none() && i.linha.is_none_or(|p| p == n + 1));
                i.linha = None;
            }
            recuperar_trecho(&v, &mut i.trecho)?;
        }
    }
    Ok(())
}
