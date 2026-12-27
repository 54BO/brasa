"""Resumo reproduzível dos pares simulados a partir de dois 1B.jsonl privados."""
import gzip
import json
from pathlib import Path
import sys

import bateria
from ensaio_sem_rede import JANELAS


def avaliar(caminho, versao):
    casos = bateria.abertos()
    assert bateria.assinatura(casos) == bateria.ABERTOS_SHA
    registros = {}
    for r in map(json.loads, caminho.read_text().splitlines()):
        t = r["turno"]
        if r["caminho"] != "http" or not t["id"].startswith("F"):
            continue
        k, n = t["id"].split(".")
        esperado = casos[k][1][int(n) - 1]
        assert all(t[c] == v for c, v in esperado.items())
        assert r["data"] == "2026-12-21" and t["id"] not in registros
        bateria.avaliar_turno(r)
        registros[t["id"]] = {
            "versao": versao, "tipo": "HTTP simulado", "id": t["id"], "mensagem": t["texto"],
            "contexto": r["contexto"], "proposta_simulada": t["transporte"] if r["chamadas"] else None,
            "leitura": r["leitura"], "resposta": r["resposta"], "esperado": t["espera"],
            "antes": r["antes"], "depois": r["depois"], "perguntas": r["perguntas"],
            "repetiu": r["repetiu"], "chamadas_simuladas": r["chamadas"], "chamadas_reais": 0,
            "tokens_reais": 0, "latencia_ia_ms": None, "divergencias": r["divergencias"],
            "primeira": r["primeira"], "turno_correto": not r["divergencias"],
        }
    assert len(registros) == 25
    for bloco in JANELAS:
        for k in bloco:
            linhas = [registros[t["id"]] for t in casos[k][1]]
            primeira = next((r["id"] for r in linhas if not r["turno_correto"]), None)
            for r in linhas:
                r.update(primeira_divergencia_fluxo=primeira, fluxo_correto=primeira is None)
                yield r


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) != 4:
        raise SystemExit("Uso: python3 -B pares_locais.py A/1B.jsonl B/1B.jsonl NOVO.jsonl.gz")
    a = avaliar(Path(sys.argv[1]), "v0.4.0")
    b = avaliar(Path(sys.argv[2]), "candidata 2")
    dados = []
    for x, y in zip(a, b, strict=True):
        assert all(x[k] == y[k] for k in ("id", "mensagem", "esperado"))
        dados.extend(json.dumps(r, ensure_ascii=False, separators=(",", ":")) for r in (x, y))
    with Path(sys.argv[3]).open("xb") as f:
        f.write(gzip.compress(("\n".join(dados) + "\n").encode(), mtime=0))
