"""Reprodução local só no lado observado. Não completa pares ou faz pedidos externos."""
import hashlib
import json
from pathlib import Path
import tempfile

import bateria
import executar
import f01_local


ARQUIVOS = {
    "F01.1-A": "46e968f8678663d45a48ea43c8d983cb5320cccdf0bef76b362e8d63d74d3e6b",
    "F01.1-B": "dc51fc2b48bd2b7c17d990aed2bb41f9023eba0395b417b4dd80c02b972cf986",
    "F02.1-B": "a462d1464486b5bcd90224539c8844be30fac81e55d951d9581d28f5f10981f2",
}


def reproduzir(copia, dados):
    pasta = copia.parent / ("reproducao-" + copia.name)
    pasta.mkdir()
    (pasta / "cargo").symlink_to(copia.parent / "cargo")
    d = copia.rename(pasta / "0.4.0")
    executar.instrumentar(d)
    sonda = d / "src/sonda.rs"
    # Enviar a string observada literalmente ao adaptador em loopback.
    fonte = sonda.read_text()
    assert fonte.count('"content":proposta.to_string()') == 1
    sonda.write_text(fonte.replace('"content":proposta.to_string()', '"content":proposta')
                     .replace('http(&client, ctx, v)', 'http(&client, ctx, x["conteudo"].clone())'))
    grupos = []
    for r in dados:
        assert r["http"] == 200 and r["fim"] == "stop" and r["contexto"]["contexto"] is None
        proposta = json.loads(r["conteudo"])
        t = dict(r["turno"], proposta=proposta, transporte=proposta, conteudo=r["conteudo"])
        grupos.append(dict(serie="principal", data=r["data"], turnos=[t]))
    (d / "entrada.json").write_text(json.dumps(grupos, ensure_ascii=False))
    executar.cargo(d, "test --locked -q sonda::comparar -- --exact")
    ordem = [(r, c) for r in dados for c in bateria.CAMINHOS]
    for linha, (real, c) in zip((d / "saida.jsonl").read_text().splitlines(), ordem, strict=True):
        r = json.loads(linha)
        assert r["caminho"] == c and r["turno"]["conteudo"] == real["conteudo"]
        bateria.avaliar_turno(r)
        for campo in ("antes", "depois", "resposta", "contexto", "chamadas", "divergencias"):
            assert r[campo] == real[campo], campo
        if c == "http":
            print(copia.name, r["turno"]["id"], r["resposta"], r["eventos"])


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Não usar -O")
    entradas = []
    for nome, sha in ARQUIVOS.items():
        raw = (executar.DOC / "rodada-5" / (nome + ".json")).read_bytes()
        assert hashlib.sha256(raw).hexdigest() == sha
        entradas.append(json.loads(raw))
    with tempfile.TemporaryDirectory(dir=Path.home(), prefix="brasa5-reproducao-") as tmp:
        base = Path(tmp)
        (base / "cargo").mkdir()
        (base / "cargo/registry").symlink_to(Path.home() / ".cargo/registry")
        for copia in f01_local.preparar(base):
            reproduzir(copia, [r for r in entradas if r["versao"] == copia.name])
