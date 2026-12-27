use super::*;

const LIMITE: &str = "Posso consultar só a sua última compra salva. Use /ultima para ver os itens.";

pub(super) fn responder(
    db: &Connection,
    conta: i64,
    pendente: bool,
    t: &str,
) -> Result<Option<String>> {
    let t = t.strip_suffix('?').unwrap_or(t);
    let pos = t
        .strip_prefix("e o ")
        .or_else(|| t.strip_prefix("e a "))
        .filter(|s| !s.contains(' '))
        .and_then(ordem);
    if !t.starts_with("quanto ") && pos.is_none() {
        return Ok(None);
    }
    let l = ultima(db, conta)?;
    if l.compras.is_empty() {
        return Ok(Some("Ainda não há compras salvas.".into()));
    }
    let explicita = t.ends_with(" na ultima compra salva");
    if pendente && !explicita {
        return Ok(Some("Há um rascunho em aberto. Para consultar a última compra salva sem alterá-lo, use /ultima.".into()));
    }
    let t = t.strip_suffix(" na ultima compra salva").unwrap_or(t);
    let prefixos = ["quanto deu", "quanto ficou", "quanto foi", "quanto"];
    if prefixos[..3].contains(&t) || explicita && t == "quanto" {
        let soma = l.compras.iter().map(Compra::total).sum();
        return Ok(Some(format!("Última compra salva: {}.", reais(soma))));
    }
    let filtro = prefixos
        .iter()
        .find_map(|p| t.strip_prefix(p)?.strip_prefix(' '))
        .unwrap_or("");
    let filtro = filtro.strip_prefix("so ").unwrap_or(filtro);
    let loja = filtro
        .strip_prefix("no ")
        .or_else(|| filtro.strip_prefix("na "));
    let produto = filtro
        .strip_prefix("o ")
        .or_else(|| filtro.strip_prefix("a "));
    let mut encontrados = vec![];
    let mut ordem = 0;
    for c in &l.compras {
        let nome = c.local.as_deref().unwrap_or_default();
        if loja == Some(chave(nome).as_str()) {
            encontrados.push((nome.to_owned(), c.total()));
        }
        for i in &c.itens {
            if pos == Some(ordem)
                || produto.is_some_and(|p| {
                    let k = produtos::normal(i.nome());
                    k == p || k.strip_prefix(p).is_some_and(|s| s.starts_with(' '))
                })
            {
                let Some(calc) = &i.calculo else {
                    return Ok(Some(LIMITE.into()));
                };
                encontrados.push((format!("{} em {nome}", i.nome()), calc.subtotal));
            }
            ordem += 1;
        }
    }
    Ok(Some(match encontrados.as_slice() {
        [] => LIMITE.into(),
        [(nome, valor)] => format!("Última compra salva: {nome} · {}.", reais(*valor)),
        _ => "Qual item da última compra salva? Indique a posição ou o nome completo.".into(),
    }))
}
