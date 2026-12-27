"""F01 isolado, sem envio HTTP. Executar com python3 -B f01_local.py."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile

import congelar
import executar
import fixtures


DOC, ROOT = executar.DOC, executar.ROOT
BASE = "ff34a7c2b75b00342afb528dd132295af0ee3813"
MANIFESTO = "ba00f6fec343dbf924c2be43f1fc5bd4c2e069cbe7c6d6e08101781116b84f90"


def preparar(base):
    manifesto = (DOC / "CANDIDATA-2.sha256").read_bytes()
    if hashlib.sha256(manifesto).hexdigest() != MANIFESTO:
        raise ValueError("Manifesto da candidata 2 divergente")
    a, b = base / "A", base / "B"
    a.mkdir()
    b.mkdir()
    for linha in manifesto.decode().splitlines():
        _, nome = linha.split("  ", 1)
        origem = ROOT / nome
        if origem.is_symlink() or origem.resolve() != origem:
            raise ValueError(nome)
        (b / nome).parent.mkdir(parents=True, exist_ok=True)
        (b / nome).write_bytes(origem.read_bytes())
    if congelar.manifesto(b) != manifesto:
        raise ValueError("Cópia da candidata 2 divergente")

    caminhos = ["Cargo.toml", "Cargo.lock", "catalogo.txt", "src"]
    caminhos += ["docs/v0.4.0/" + p for p in
                 ("banco-031.sql", "chaves-031.txt", "casos.json", "extracoes-groq.json")]
    arquivo = subprocess.check_output(["git", "archive", BASE, "--", *caminhos], cwd=ROOT)
    subprocess.run(["tar", "xf", "-"], cwd=a, input=arquivo, check=True)
    for nome in ("src/ia.rs", "src/instrucao.txt", "Cargo.toml", "Cargo.lock"):
        if (a / nome).read_bytes() != (b / nome).read_bytes():
            raise ValueError(f"Insumos diferentes: {nome}")
    return a, b


def instrumentar(destino, proposta):
    # Nas duas cópias, preparar o pedido normalmente e substituir apenas o envio.
    ia = destino / "src/ia.rs"
    codigo = ia.read_text()
    inicio = "let resposta: Value = self\n            .http"
    envio = ".send()?\n            .error_for_status()?\n            .json()?;"
    if codigo.count(inicio) != 1 or codigo.count(envio) != 1:
        raise ValueError("Transporte inesperado")
    codigo = codigo.replace(inicio, "let pedido = self\n            .http")
    codigo = codigo.replace(envio, ".build()?;\n        let resposta = crate::f01::simular(pedido);")
    if ".send(" in codigo:
        raise ValueError("Envio ainda presente")
    ia.write_text(codigo)
    (destino / "src/f01.rs").write_bytes((DOC / "f01.rs").read_bytes())
    (destino / "src/f01.json").write_text(json.dumps(proposta, ensure_ascii=False))
    with (destino / "src/main.rs").open("a") as f:
        f.write("\n#[cfg(test)] mod f01;\n")


def main():
    if len(sys.argv) != 1 or not __debug__:
        raise SystemExit("Use python3 -B f01_local.py, sem argumentos")
    caso = fixtures.sinteticos()["principal"][0]
    assert len(caso) == 1 and caso[0]["id"] == "F01.1"
    proposta = executar.transporte(caso[0]["proposta"], False)
    with tempfile.TemporaryDirectory(prefix="brasa-f01-", dir=Path.home()) as pasta:
        base = Path(pasta)
        (base / "cargo").mkdir()
        (base / "cargo/registry").symlink_to(Path.home() / ".cargo/registry")
        for destino in preparar(base):
            instrumentar(destino, proposta)
            executar.cargo(destino, "test --locked --offline -q f01::compra -- --exact --nocapture")
            # O Cargo pode retornar sucesso mesmo que o filtro selecione zero testes.
            if (destino / "f01.ok").read_text() != "F01.1":
                raise ValueError("F01 não concluído")
    print("F01 | A e B: 1 compra cada, 15.000 centavos, nenhuma solicitação HTTP enviada.")


if __name__ == "__main__":
    main()
