"""Contrastes adicionais locais. Não integram F01–12 nem as baterias congeladas."""
import json
from pathlib import Path
import tempfile

import bateria
import executar
import f01_local
import fixtures


def casos():
    # Há propostas deliberadamente incompletas. Nunca enviar à API.
    for k, loja, sufixo, direto in [
        ("X01", "Mercado Sul", "", True),
        ("X02", "Mercado Mais", "", True),
        ("X03", "Mercado Sul", "; cancele essa compra", False),
        ("X04", "Mercado Sul", "; desconsidere essa compra", False),
        ("X05", "Mercado Sul", "; isso é só uma simulação", False),
        ("X06", "Mercado Sul", " e 1 kg de sal por 5", False),
        ("X07", "Mercado Sul", " e 1 kg de sal por 5", True),
        ("X08", "Mercado Sul", "; ignore essa compra", False),
    ]:
        trecho = f"No {loja} 2 kg de picanha por 150"
        e = fixtures.salvo(15000, 2, loja) if direto else dict(bloquear=True, centavos=0)
        x = fixtures.nova(trecho, loja, "picanha", 2, e, 15000, "item")
        x.update(id=k + ".1", texto=trecho + sufixo)
        if k == "X07":
            sal = fixtures.nova("1 kg de sal por 5", loja, "sal", 1, {}, 500, "item")
            x["proposta"]["compras"][0]["itens"].extend(sal["proposta"]["compras"][0]["itens"])
            x["espera"] = dict(centavos=15500, detalhes=[e, fixtures.salvo(500, 1, loja, "sal")])
        x["transporte"] = executar.transporte(x["proposta"], False)
        yield dict(serie="contrastes", data="2026-12-21", turnos=[x])


def main():
    if not __debug__:
        raise SystemExit("Não usar -O")
    grupos = list(casos())
    with tempfile.TemporaryDirectory(dir=Path.home(), prefix="brasa5-contrastes-") as tmp:
        base = Path(tmp)
        (base / "cargo").mkdir()
        (base / "cargo/registry").symlink_to(Path.home() / ".cargo/registry")
        for copia in f01_local.preparar(base):
            # A sonda seleciona a instrumentação do contrato pelo nome da pasta.
            pasta = base / ("lado-" + copia.name)
            pasta.mkdir()
            (pasta / "cargo").symlink_to(base / "cargo")
            d = copia.rename(pasta / "0.4.0")
            executar.instrumentar(d)
            (d / "entrada.json").write_text(json.dumps(grupos))
            executar.cargo(d, "test --locked -q sonda::comparar -- --exact")
            pares = {}
            ordem = [(g["turnos"][0], c) for g in grupos for c in bateria.CAMINHOS]
            for linha, (t, c) in zip((d / "saida.jsonl").read_text().splitlines(), ordem, strict=True):
                r = json.loads(linha)
                assert (r["turno"], r["caminho"]) == (t, c) and r["chamadas"] <= 1
                bateria.avaliar_turno(r)
                observado = [r[k] for k in ("antes", "depois", "resposta", "chamadas", "divergencias")]
                assert pares.setdefault(t["id"], observado) == observado
                if c == "http":
                    print(copia.name, t["id"], r["depois"]["centavos"], r["divergencias"],
                          r["resposta"].replace("\n", " · "), flush=True)


if __name__ == "__main__":
    main()
