"""Sonda 1A e bateria aberta 1B, contrato 0.4.0, cópia privada descartável."""
import argparse
import json
import shutil
import subprocess
import tempfile
from pathlib import Path

import avaliar
import bateria
import executar


def comparar(restaurada, testes_antes):
    root = executar.ROOT
    base = Path(tempfile.mkdtemp(prefix="brasa-local-"))
    print(base, flush=True)
    (base / "cargo").mkdir()
    (base / "cargo/registry").symlink_to(Path.home() / ".cargo/registry")
    dest = base / "0.4.0"  # seleciona a instrumentação do contrato antigo
    dest.mkdir()
    paths = ["Cargo.toml", "Cargo.lock", "catalogo.txt", "src"]
    paths += ["docs/v0.4.0/" + p for p in
              ("banco-031.sql", "chaves-031.txt", "casos.json", "extracoes-groq.json")]
    if restaurada or testes_antes:
        data = subprocess.check_output(["git", "archive", executar.REVS["0.4.0"], "--", *paths],
                                       cwd=root)
        subprocess.run(["tar", "xf", "-"], cwd=dest, input=data, check=True)
        if testes_antes:
            (dest / "docs/v0.6.0").mkdir()
            for p in ["src/financeiros.rs", "src/propriedades.rs", "docs/v0.6.0/financeiros.json"]:
                shutil.copyfile(root / p, dest / p)
            with (dest / "src/main.rs").open("a") as f:
                f.write("\n#[cfg(test)] mod financeiros;\n#[cfg(test)] mod propriedades;\n")
            executar.cargo(dest, "test --locked -q -- financeiros propriedades")
            return
    else:
        paths.remove("src")
        paths += [str(p.relative_to(root)) for p in (root / "src").rglob("*.rs")]
        paths += ["src/banco.sql", "src/instrucao.txt", "docs/v0.6.0/financeiros.json"]
        for p in paths:
            (dest / p).parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(root / p, dest / p)
    executar.instrumentar(dest)
    for nome, grupos in [("1A", executar.entradas(base, False)),
                         ("1B", bateria.grupos(bateria.abertos(), False))]:
        (dest / "entrada.json").write_text(json.dumps(grupos, ensure_ascii=False))
        executar.cargo(dest, "test --locked -q sonda::comparar -- --exact")
        arquivo = (dest / "saida.jsonl").rename(base / f"{nome}.jsonl")
        ordem = [(g["serie"], c, t) for g in grupos for c in bateria.CAMINHOS for t in g["turnos"]]
        pares = {}
        resultados = {c: {} for c in bateria.CAMINHOS}
        for linha, (serie, c, x) in zip(arquivo.read_text().splitlines(), ordem, strict=True):
            r = json.loads(linha)
            assert (r["serie"], r["caminho"], r["turno"]) == (serie, c, x)
            if "nao_executado" in r:
                assert nome == "1A" and x.get("somente_se_pendente")
                continue
            if c != "dominio":
                par = [r[k] for k in ("antes", "depois", "chamadas", "contexto", "resposta", "leitura")]
                assert pares.setdefault(x["id"], par) == par
            assert r["chamadas"] <= 1
            if nome == "1A":
                avaliar.diagnostico(r)
            else:
                bateria.avaliar_turno(r)
            k = x["id"] if nome == "1A" else x["id"].split(".")[0]
            res = resultados[c]
            res.setdefault(k, "")
            if r["divergencias"] and not res[k]:
                res[k] = x["id"] + ":" + ",".join(r["divergencias"])
        for c, res in resultados.items():
            print(nome, c, f"{list(res.values()).count('')}/{len(res)}",
                  *(v for v in res.values() if v))


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Remova -O para habilitar as verificações")
    parser = argparse.ArgumentParser()
    modo = parser.add_mutually_exclusive_group()
    modo.add_argument("--restaurada", action="store_true")
    modo.add_argument("--testes-antes", action="store_true")
    args = parser.parse_args()
    comparar(args.restaurada, args.testes_antes)
