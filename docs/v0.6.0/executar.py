"""Etapa 1A. Executar com python3 -B. Somente revisões fixas e dados fictícios."""
import json
import os
import subprocess
import tempfile
import tomllib
from copy import deepcopy
from pathlib import Path
from fixtures import historico, sinteticos
from avaliar import relatar

os.umask(0o077)
DOC = Path(__file__).resolve().parent
ROOT = DOC.parents[1]
REVS = {
    "0.4.0": "ff34a7c2b75b00342afb528dd132295af0ee3813",
    "0.5.0": "d28a81ce9db5a2bc99f648ae1ab09c115495aa13",
    "0.5.1": "32a8dc23b0c5f08a22487e64c11f1b6053d6646c",
}
CHECKS = ["fmt --check", "clippy --locked --all-targets -- -D warnings",
          "test --locked", "test --release --locked", "build --release --locked"]


def cargo(dest, command):
    home = dest.parent
    env = dict(PATH="/usr/bin:/bin", HOME=str(home), TMPDIR=str(dest),
               CARGO_HOME=str(home / "cargo"), CARGO_NET_OFFLINE="true",
               CARGO_TARGET_DIR=str(home / ("target-" + dest.name)),
               CARGO_BUILD_JOBS="4", LANG="C.UTF-8")
    print(dest.name, "cargo", command, flush=True)
    subprocess.run(["cargo", *command.split()], cwd=dest, env=env, check=True)


def extrair():
    base = Path(tempfile.mkdtemp(prefix="brasa-1A-", dir=Path.home()))
    print(base, flush=True)
    (base / "cargo").mkdir()
    (base / "cargo/registry").symlink_to(Path.home() / ".cargo/registry")
    for versao, sha in REVS.items():
        dest = base / versao
        dest.mkdir()
        paths = ["Cargo.toml", "Cargo.lock", "catalogo.txt", "src"]
        paths += ["docs/v0.4.0/" + p for p in
                  ("banco-031.sql", "chaves-031.txt", "casos.json", "extracoes-groq.json")]
        if versao != "0.4.0":
            paths.append("docs/v0.5.0/casos.json")
        data = subprocess.check_output(["git", "archive", sha, "--", *paths], cwd=ROOT)
        subprocess.run(["tar", "xf", "-"], cwd=dest, input=data, check=True)
        for file in ("Cargo.toml", "Cargo.lock"):
            packages = tomllib.loads((dest / file).read_text())["package"]
            if isinstance(packages, list):
                packages = next(p for p in packages if p["name"] == "brasa")
            assert packages["version"] == versao
    return base


def transporte(v, novo):
    if v is None:
        return None
    p = deepcopy(v)
    if novo:
        assert p.pop("pergunta", None) is None
        p.setdefault("duvida", None)
        p["consulta"] = dict.fromkeys(["escopo", "produto", "local", "linha"])
    else:
        p.setdefault("pergunta", None)
    p.setdefault("total_conjunto", None)
    p.setdefault("evidencia_total", None)
    for c in p["compras"]:
        for campo in "alvo local data total_informado evidencia_total".split():
            c.setdefault(campo, None)
        for i in c["itens"]:
            campos = "linha produto quantidade unidade conteudo unidade_conteudo preco base cotacao operacao"
            if novo:
                campos += " anterior destino subtotal evidencia_subtotal"
            for campo in campos.split():
                i.setdefault(campo, None)
    return p


def entradas(base, novo):
    orig = historico(base / "0.4.0/docs/v0.4.0")
    series = {"original": orig}
    if novo:
        series["adaptado"] = deepcopy(orig)
    series.update(sinteticos())
    grupos = []
    for serie, fluxos in series.items():
        for seq in fluxos:
            for x in seq:
                x["transporte"] = (x["proposta"] if serie == "original"
                                   else transporte(x["proposta"], novo))
            data = "2026-12-18" if serie in ("original", "adaptado") else "2026-12-21"
            grupos.append(dict(serie=serie, data=data, turnos=seq))
    return grupos


def instrumentar(dest):
    src = dest / "src"
    with (src / "main.rs").open("a") as f:
        f.write("\n#[cfg(test)] mod sonda;\n")
    (src / "sonda.rs").write_bytes((DOC / "sonda.rs").read_bytes())
    if dest.name == "0.4.0":
        with (src / "ia.rs").open("a") as f:
            f.write("""
#[cfg(test)]
pub(crate) fn validar(v: Value, _: &Value) -> Result<Leitura> {
    ensure!(formato(&v, &schema()));
    Ok(serde_json::from_value(v)?)
}
""")
    else:
        path = src / "ia.rs"
        code = path.read_text()
        key = "normalizar_sem_preco(&mut v, texto);"
        if key in code:
            code = code.replace(key, key + '\n crate::sonda::evento("normalizada",v.clone());')
        path.write_text(code)
    path = src / "evidencia.rs"
    code = path.read_text()
    sig = "pub fn conferir(i: &mut Item, texto: &str, unico: bool, loja: Option<&str>) -> Result<()> {"
    assert code.count(sig) == 1
    path.write_text(code.replace(sig, sig + """
    let antes = serde_json::json!(i);
    let r = original(i, texto, unico, loja);
    crate::sonda::evento("conferir", serde_json::json!({
        "antes":antes, "depois":i, "unico":unico, "erro":r.as_ref().err().map(ToString::to_string)
    }));
    r
}
""" + sig.replace("pub fn conferir", "fn original")))
    path = src / "conversa.rs"
    code = path.read_text()
    key = "let mut leitura = match interpretar("
    assert code.count(key) == 1
    code = code.replace("Ok(v) => v,\n        Err(e) => {",
        'Ok(v) => { crate::sonda::evento("leitura",Value::Null); v },\n        Err(e) => {', 1)
    assert 'evento("leitura"' in code
    path.write_text(code)


def comparar(base):
    for v in REVS:
        dest = base / v
        # Os testes próprios já terminaram; não reutilizar fontes instrumentados.
        instrumentar(dest)
        grupos = entradas(base, v != "0.4.0")
        (dest / "entrada.json").write_text(json.dumps(grupos, ensure_ascii=False))
        cargo(dest, "test --locked sonda::comparar -- --exact")
        rows = [json.loads(s) for s in (dest / "saida.jsonl").read_text().splitlines()]
        assert len(rows) == 3 * sum(len(g["turnos"]) for g in grupos)
    relatar(base, REVS)


if __name__ == "__main__":
    base = extrair()
    for v in REVS:
        for cmd in CHECKS:
            cargo(base / v, cmd)
    comparar(base)
