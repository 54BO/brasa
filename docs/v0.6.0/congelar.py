"""Cópia privada dos insumos da compilação e dos testes. Não lê a reserva."""
import hashlib
import os
from pathlib import Path
import tempfile


def caminhos(raiz):
    arquivos = ["Cargo.toml", "Cargo.lock", "catalogo.txt", "src/banco.sql", "src/instrucao.txt",
                "docs/v0.6.0/financeiros.json"]
    arquivos += ["docs/v0.4.0/" + p for p in
                 ("banco-031.sql", "chaves-031.txt", "casos.json", "extracoes-groq.json")]
    arquivos += [str(p.relative_to(raiz)) for p in (raiz / "src").rglob("*.rs")]
    return sorted(arquivos)


def manifesto(raiz):
    return "".join(f"{hashlib.sha256((raiz / p).read_bytes()).hexdigest()}  {p}\n"
                   for p in caminhos(raiz)).encode()


def congelar():
    os.umask(0o077)
    raiz = Path(__file__).resolve().parents[2]
    destino = Path(tempfile.mkdtemp(prefix="brasa-congelada-"))
    for p in caminhos(raiz):
        if (raiz / p).is_symlink():
            raise ValueError(p)
        arquivo = destino / p
        arquivo.parent.mkdir(parents=True, exist_ok=True)
        with arquivo.open("xb") as f:
            f.write((raiz / p).read_bytes())
        arquivo.chmod(0o400)
    dados = manifesto(destino)
    if dados != manifesto(raiz):
        raise ValueError("Os insumos mudaram durante a cópia")
    with (destino / "CANDIDATA.sha256").open("xb") as f:
        f.write(dados)
    print(destino, hashlib.sha256(dados).hexdigest())


if __name__ == "__main__":
    congelar()
