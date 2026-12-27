"""Etapa 4. Exclusivo da avaliação final separada, sobre uma cópia congelada."""
import argparse
from concurrent.futures import ThreadPoolExecutor
from copy import deepcopy
import gzip
import hashlib
import json
from pathlib import Path
import shutil
import tempfile

import bateria
import congelar
import executar


def preparar(base, nome, fonte):
    raiz = base / nome
    raiz.mkdir()
    (raiz / "cargo").symlink_to(base / "cargo")
    dest = raiz / "0.4.0"  # instrumentação do contrato da candidata
    for p in congelar.caminhos(fonte):
        (dest / p).parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(fonte / p, dest / p)
    assert congelar.manifesto(fonte) == congelar.manifesto(dest)
    return dest


def rodar(versao, dest, casos):
    grupos = []
    for cat, seq in deepcopy(casos).values():
        for x in seq:
            x["transporte"] = executar.transporte(x["proposta"], versao in ("0.5.0", "0.5.1"))
        grupos.append(dict(serie=cat, data="2026-12-21", turnos=seq))
    executar.instrumentar(dest)
    (dest / "entrada.json").write_text(json.dumps(grupos, ensure_ascii=False))
    executar.cargo(dest, "test --locked -q sonda::comparar -- --exact")
    ordem = [(g["serie"], c, t) for g in grupos for c in bateria.CAMINHOS for t in g["turnos"]]
    pares, registros = {}, []
    with (dest / "saida.jsonl").open() as f:
        for linha, (cat, caminho, t) in zip(f, ordem, strict=True):
            r = json.loads(linha)
            assert (r["serie"], r["caminho"], r["turno"]) == (cat, caminho, t)
            assert "nao_executado" not in r and r["chamadas"] <= 1
            if caminho != "dominio":
                par = [r[k] for k in ("antes", "depois", "chamadas", "contexto", "resposta", "leitura")]
                assert pares.setdefault(t["id"], par) == par
            r["versao"] = versao
            bateria.avaliar_turno(r)
            registros.append(r)
    return registros


def avaliar(fonte, anterior, reexecucao):
    manifesto = congelar.manifesto(fonte)
    arquivo = "CANDIDATA-2.sha256" if reexecucao else "CANDIDATA.sha256"
    assert manifesto == (executar.DOC / arquivo).read_bytes()
    print("Manifesto", hashlib.sha256(manifesto).hexdigest(), flush=True)
    from reserva1b import reserva
    casos = reserva()
    bateria.conferir(casos, reserva=True)
    assert bateria.assinatura(casos) == "c7e6d585055b7e7a2b8084254b2a845befa0697dfaa2e106300305285f120c8a"
    if reexecucao:
        base = Path(tempfile.mkdtemp(prefix="brasa-reexecucao-"))
        print(base, flush=True)
        (base / "cargo").mkdir()
        (base / "cargo/registry").symlink_to(Path.home() / ".cargo/registry")
        versoes = {"Congelada 2": preparar(base, "final", fonte)}
    else:
        base = executar.extrair()
        versoes = {v: base / v for v in executar.REVS}
        if anterior:
            versoes["Etapa 3"] = preparar(base, "antes", anterior)
        versoes["Congelada"] = preparar(base, "final", fonte)
    resumo = {}
    with ThreadPoolExecutor(max_workers=2) as pool, (base / "reserva.jsonl").open("x") as out:
        tarefas = {v: pool.submit(rodar, v, dest, casos) for v, dest in versoes.items()}
        for v, tarefa in tarefas.items():
            registros = tarefa.result()
            for r in registros:
                print(json.dumps(r, ensure_ascii=False, separators=(",", ":")), file=out)
                turno = r["turno"]["id"]
                k = (v, r["caminho"], turno.split(".")[0])
                if resumo.setdefault(k, "OK") == "OK" and r["divergencias"]:
                    resumo[k] = turno + " " + r["divergencias"][0]
            out.flush()
            for c in bateria.CAMINHOS:
                falhas = [resumo[v, c, k] for k in casos if resumo[v, c, k] != "OK"]
                chamadas = sum(r["chamadas"] for r in registros if r["caminho"] == c)
                print(v, c, f"{len(casos)-len(falhas)}/{len(casos)}", chamadas, falhas, flush=True)
    dados = (base / "reserva.jsonl").read_bytes()
    nome = "reexecucao" if reexecucao else "reserva"
    (base / f"{nome}.jsonl.gz").write_bytes(gzip.compress(dados, mtime=0))
    with (base / f"{nome.upper()}.md").open("x") as out:
        titulo = "reexecução de casos conhecidos" if reexecucao else "primeira rodada"
        print(f"# Etapa 4 · reserva · {titulo}\n", file=out)
        print("Manifesto SHA-256:", f"`{hashlib.sha256(manifesto).hexdigest()}`. "
              f"[Traços]({nome}.jsonl.gz), SHA-256 do JSONL:", f"`{hashlib.sha256(dados).hexdigest()}`.\n", file=out)
        print("32 cenários, 46 turnos por versão e caminho. H/V: HTTP simulado e validação; "
              "D: domínio. OK exige todos os turnos. Caso contrário: ID e primeira diferença "
              "do [oráculo fixado](BASELINE.md). [Diagnóstico e limites](CONTINUIDADE.md).\n", file=out)
        colunas = ["ID"] + [f"{v} {c}" for v in versoes for c in ("H/V", "D")]
        print("| " + " | ".join(colunas) + " |", file=out)
        print("|" + "---|" * len(colunas), file=out)
        for k in sorted(casos):
            linha = [k]
            for v in versoes:
                assert resumo[v, "http", k] == resumo[v, "validacao", k]
                linha.extend([resumo[v, "http", k], resumo[v, "dominio", k]])
            print("| " + " | ".join(linha) + " |", file=out)


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Não executar com -O")
    parser = argparse.ArgumentParser()
    parser.add_argument("congelada", type=Path)
    modo = parser.add_mutually_exclusive_group()
    modo.add_argument("--anterior", type=Path, help="Cópia privada da etapa 3, se disponível")
    modo.add_argument("--reexecucao", action="store_true", help="Segundo congelamento, casos conhecidos")
    args = parser.parse_args()
    avaliar(args.congelada.resolve(), args.anterior.resolve() if args.anterior else None, args.reexecucao)
