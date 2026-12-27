"""Troca de versão com rascunho comum e duas lojas. Apenas SQLite sintético."""
import json
from pathlib import Path
import shutil
import sqlite3
import subprocess
import tempfile

import executar
import f01_local
import fixtures


def conferir(arquivo):
    assert not Path(str(arquivo) + "-wal").exists()
    with sqlite3.connect(f"file:{arquivo}?mode=ro&immutable=1", uri=True) as db:
        assert db.execute("pragma integrity_check").fetchall() == [("ok",)]
        assert db.execute("pragma foreign_key_check").fetchall() == []
        assert db.execute("select sum(total_centavos) from compras_ativas").fetchone() == (23000,)
        return db.execute("select conta,pergunta from rascunhos order by conta").fetchall()


def main():
    if not __debug__:
        raise SystemExit("Não usar -O")
    casos = {x["id"]: x for serie in fixtures.sinteticos().values() for seq in serie for x in seq}
    with tempfile.TemporaryDirectory(dir=Path.home(), prefix="brasa5-troca-") as tmp:
        base = Path(tmp)
        (base / "cargo").mkdir()
        (base / "cargo/registry").symlink_to(Path.home() / ".cargo/registry")
        a, b = f01_local.preparar(base)
        for d in (a, b):
            ids = ["F03.1", "escopo.1"] + (["escopo.2"] if d == b else [])
            turnos = [dict(conta=1 if k == "F03.1" else 2, id=int(k[-1]), texto=casos[k]["texto"],
                           proposta=casos[k]["proposta"], saldo=0 if k == "F03.1" else 23000)
                      for k in ids]
            (d / "src/pendencias.json").write_text(json.dumps(turnos))
            shutil.copyfile(executar.DOC / "compatibilidade.rs", d / "src/compatibilidade.rs")
            with (d / "src/main.rs").open("a") as f:
                f.write("\n#[cfg(test)] mod compatibilidade;\n")
            executar.cargo(d, "test --locked -q compatibilidade::preparar -- --exact --nocapture")
            assert len(conferir(d / "origem.sqlite")) == len(ids) - 1
        falhas = []
        for origem, destino in [(a, b), (b, b), (b, a)]:
            par = origem.name + "→" + destino.name
            print(par, flush=True)
            copia = destino / "destino.sqlite"
            assert not copia.exists()
            shutil.copyfile(origem / "origem.sqlite", copia)
            try:
                executar.cargo(destino, "test --locked -q compatibilidade::retomar -- --exact --nocapture")
            except subprocess.CalledProcessError:
                falhas.append(par)
            print("Pendências restantes:", conferir(copia))
            copia.rename(destino / (par + ".sqlite"))
        if falhas:
            raise SystemExit("Incompatibilidade: " + ", ".join(falhas))


if __name__ == "__main__":
    main()
