"""Etapa 5. Sem argumento só compila e verifica o bloqueio antes do envio."""
import json
import os
from pathlib import Path
import re
import resource
import stat
import subprocess
import sys
import tempfile
import time

import bateria
import ensaio_sem_rede
import f01_local

DOC = Path(__file__).resolve().parent
ORDEM = [k for bloco in ensaio_sem_rede.JANELAS for k in bloco]
REGISTRO = DOC / "rodada-5"


def exigir(condicao, motivo):
    if not condicao:
        raise SystemExit("Parada: " + motivo)


def chave():
    pasta = Path.home() / ".config/brasa-dev"
    for p in [pasta.parent, pasta]:
        s = p.lstat()
        exigir(stat.S_ISDIR(s.st_mode) and s.st_uid == os.getuid() and not s.st_mode & 0o022,
               "diretório inseguro")
    with open(os.open(pasta / "groq.key", os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK), "rb") as f:
        s = os.fstat(f.fileno())
        exigir(stat.S_ISREG(s.st_mode) and s.st_uid == os.getuid() and s.st_nlink == 1
               and not s.st_mode & 0o077 and s.st_size < 256, "arquivo inseguro")
        valor = f.read(256)
    exigir(re.fullmatch(rb"gsk_[a-zA-Z0-9_-]{24,200}\r?\n?", valor), "formato de credencial")
    return valor.strip()


def preparar(d, pares):
    src = d / "src"
    ia = src / "ia.rs"
    codigo = ia.read_text()
    for antigo, novo in [
        ('"temperature":0,', '"temperature":0,"max_completion_tokens":1024,'),
        ("let resposta: Value = self", "let http = self"),
        (".send()?\n            .error_for_status()?\n            .json()?;",
         ".send()?;\n        let resposta = crate::externa::resposta(http)?;")
    ]:
        exigir(codigo.count(antigo) == 1, "adaptador inesperado")
        codigo = codigo.replace(antigo, novo)
    exigir(codigo.count(".send()") == 1, "transporte")
    ia.write_text(codigo)
    # Reaproveitar apenas as consultas SQLite das sondas; nenhuma proposta de teste.
    sonda = (DOC / "sonda.rs").read_text()
    estado = sonda[sonda.index("fn estado("):sonda.index("fn http(")]
    f01 = (DOC / "f01.rs").read_text()
    sql = f01[f01.index("    let correto:"):f01.index("    assert!(correto,")]
    fonte = ((DOC / "externa.rs").read_text() + "\nuse rusqlite::Connection;\n" + estado
             + 'fn conferir_f01(db:&Connection)->anyhow::Result<bool>{\n'
             + 'const DATA:&str="2026-12-21";\n' + sql + "Ok(correto)\n}\n")
    exigir("simular" not in fonte and "proposta" not in fonte, "instrumentação")
    (src / "externa.rs").write_text(fonte)
    textos = {k: [t["texto"] for t in turnos] for k, turnos in pares.items()}
    (src / "mensagens.json").write_text(json.dumps(textos, ensure_ascii=False))
    with (src / "main.rs").open("a") as f:
        f.write("\n#[cfg(test)] mod externa;\n")
    env = dict(PATH="/usr/bin:/bin", HOME=str(d.parent), TMPDIR=str(d), LANG="C.UTF-8",
               CARGO_NET_OFFLINE="true", CARGO_HOME=str(d.parent / "cargo"),
               CARGO_TARGET_DIR=str(d.parent / ("target-" + d.name)), CARGO_BUILD_JOBS="4")
    saida = subprocess.check_output(["cargo", "test", "--locked", "--offline", "--no-run",
                                     "-q", "--message-format=json-render-diagnostics"], cwd=d, env=env)
    executavel, = [v["executable"] for v in map(json.loads, saida.splitlines())
                   if v.get("executable") and v["profile"]["test"]]
    return [executavel, "--exact", "externa::par", "--nocapture"], env


def gravar(nome, dados):
    with (REGISTRO / nome).open("x") as f:
        json.dump(dados, f, ensure_ascii=False, indent=2)
        f.write("\n")
        f.flush()
        os.fsync(f.fileno())
    fd = os.open(REGISTRO, os.O_DIRECTORY)
    try:
        os.fsync(fd)
    finally:
        os.close(fd)


def verificar(r):
    bateria.avaliar_turno(r)
    falhas = r["divergencias"]
    if not r["reentrega"] or not r["f01"]:
        falhas.append("persistência ou reentrega")
    if r["turno"]["id"] == "F01.1":
        if r["resposta"] != "Anotei ✅\nSul · 21/12/2026\n2 kg de picanha · R$ 150,00 (R$ 75,00/kg)":
            falhas.append("resposta F01")
        if r["chamadas"] != 1:
            falhas.append("chamada F01")
    if r["chamadas"]:
        if r.get("http") != 200 or r["erro"] or r.get("fim") != "stop" or \
                r.get("modelo") != "openai/gpt-oss-120b":
            falhas.insert(0, "falha HTTP, modelo ou leitura")
        if not (all(type(r.get(k)) is int and r[k] > 0 for k in ("entrada", "saida", "total"))
                and r["entrada"] + r["saida"] == r["total"] < 8000):
            falhas.append("consumo incerto ou limite")
        h = r.get("limites", {})
        if not (h.get("x-ratelimit-limit-requests") == 100 and h.get("x-ratelimit-limit-tokens") == 8000
                and (h.get("x-ratelimit-remaining-requests") or 0) > 0
                and (h.get("x-ratelimit-remaining-tokens") or 0) > 0):
            falhas.append("limites indisponíveis, divergentes ou esgotados")
    if not falhas:
        conferir_preco(r)
    r["conclusao_correta"] = not falhas
    r["primeira_divergencia"] = falhas[0] if falhas else None
    # Recusa sem perda: encerrar esse lado do diálogo, sem inventar a continuação.
    recusa = (falhas and r["antes"] == r["depois"] and r["chamadas"] == 1
              and not r["turno"]["id"].startswith("F01.")
              and "sem confirmação" in falhas and r["reentrega"] and not r["erro"]
              and not r["resposta"].startswith(("Corrigi", "Anotei"))
              and not any(x.startswith(("falha", "consumo", "limites")) for x in falhas))
    r["parada"] = bool(falhas and not recusa)


def conferir_preco(r):
    k = r["turno"]["id"]
    d = r["depois"]
    falhas = r["divergencias"]
    if d["rascunhos"]:
        compra, = d["rascunhos"][0]["dados"]["compras"]
        item, = compra["itens"]
        base, cot = {"F04.2": ("medida", "kg"), "F05.2": ("incerta", None),
                     "F08.1": ("item", None)}.get(k, (None, None))
        if (item["base"], item["cotacao"]) != (base, cot) or compra["data"] != r["data"]:
            falhas.append("base ou data pendente")
    else:
        for item in d["itens_comprados"]:
            base, cot, preco, custo = {
                "F01": ("item", None, 15000, 7500), "F02": ("medida", "kg", 4500, 4500),
                "F03": ("medida", "kg", 3500, 3500), "F04": ("medida", "kg", 3000, 3000),
                "F05": ("medida", "kg", 8900, 8900), "F06": ("medida", "kg", 8900, 8900),
                "F07": ("unidade", None, 1290, 1290), "F08": ("item", None, 16000, 8000)
            }.get(k[:3], ("medida", "kg", 8000, 8000))
            if (item["base"], item["cotacao"], item["preco_centavos"], item["custo_centavos"]) != (
                    base, cot, preco, custo):
                falhas.append("base, cotação ou custo")
    if r["repetiu"] and k != "F12.3":
        falhas.append("repetição sem progresso")


def reservar(nome, ctx):
    tentativas = sorted(REGISTRO.glob("*.tentativa.json"))
    exigir(2 <= len(tentativas) < 48, "teto de tentativas")
    ultimo = 0
    total = 0
    for arquivo in tentativas:
        pedido = json.loads(arquivo.read_text())
        resultado = json.loads((REGISTRO / (pedido["id"] + ".json")).read_text())
        exigir(resultado["chamadas"] == 1 and not resultado.get("parada") and resultado["total"] > 0,
               "consumo incerto")
        total += resultado["total"]
        ultimo = max(ultimo, pedido["instante"] + resultado["ia_us"] / 1e6)
    exigir(total + 8000 < 200000, "margem diária")
    # Não há sondagem nem reenvio. Espaçamento aplicado apenas se o Rust pedir IA.
    atraso = ultimo + 61 - time.time()
    if atraso > 0:
        time.sleep(atraso)
    exigir(time.time() >= ultimo + 61, "relógio")
    segredo = chave()
    gravar(nome + ".tentativa.json", dict(id=nome, instante=time.time(), pedido=ctx))
    return segredo


def executar(d, comando, env, caso, turnos, real):
    with subprocess.Popen(comando, cwd=d, env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                          stderr=subprocess.DEVNULL) as proc:
        try:
            proc.stdin.write((caso + "\n").encode())
            for t in turnos:
                r = dict(versao=d.name, turno=t, data="2026-12-21", caminho="http", serie="principal",
                         eventos=[], contexto=None)
                nome = t["id"] + "-" + d.name
                proc.stdin.write(b"turno\n")
                proc.stdin.flush()
                segredo = None
                for linha in proc.stdout:
                    if not linha.startswith(b"ETAPA5 "):
                        continue
                    if segredo:
                        exigir(segredo not in linha and b"gsk_" not in linha, "conteúdo sensível")
                    evento = json.loads(linha[7:])
                    if "contexto" in evento:
                        ctx = evento["contexto"]
                        exigir(r["contexto"] is None and not t["texto"].startswith("/")
                               and ctx["mensagem"] == t["texto"] and ctx["hoje"] == r["data"],
                               "contexto ou chamada indevida")
                        if t["id"].endswith(".1"):
                            exigir(ctx == dict(mensagem=t["texto"], hoje=r["data"], contexto=None),
                                   "contexto inicial")
                        if not real:
                            print(nome, "pedido conferido; bloqueado antes da credencial")
                            return
                        exigir(caso in ORDEM[1:] and len(json.dumps(ctx)) < 1024, "escopo ou contexto")
                        segredo = reservar(nome, ctx)
                        proc.stdin.write(segredo + b"\n")
                        proc.stdin.flush()
                    r.update(evento)
                    if "resposta" in evento:
                        break
                else:
                    raise SystemExit("Parada: teste interrompido ou ausente; não repetir")
                exigir(real and r["chamadas"] == int(segredo is not None), "contagem")
                verificar(r)
                gravar(nome + ".json", r)
                print(nome, r.get("http"), r.get("total"), r["ia_us"], r["turno_us"],
                      r["depois"]["centavos"], r["divergencias"], flush=True)
                exigir(not r["parada"], nome)
                if r["divergencias"]:
                    return
            exigir(proc.wait(timeout=10) == 0, "falha no teste")
        finally:
            if proc.poll() is None:
                proc.kill()


def main():
    os.umask(0o077)
    resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
    exigir(__debug__ and sys.argv[1:] in ([], ["--free-restantes"]), "modo inválido")
    real = bool(sys.argv[1:])
    casos = bateria.abertos()
    bateria.conferir(casos)
    exigir(bateria.assinatura(casos) == bateria.ABERTOS_SHA, "bateria alterada")
    pares = {k: [{c: t[c] for c in ("id", "texto", "espera")} for t in casos[k][1]] for k in ORDEM}
    exigir(len(pares) == 12 and sum(len(v) for v in pares.values()) == 25, "amostra")
    if real:
        exigir(not REGISTRO.is_symlink() and REGISTRO.is_dir(), "F01 ausente")
        exigir({p.name for p in REGISTRO.iterdir()} ==
               {f"F01.1-{v}{s}.json" for v in "AB" for s in ("", ".tentativa")},
               "rodada já iniciada ou inconsistente; não repetir")
        for v in "AB":
            r = json.loads((REGISTRO / f"F01.1-{v}.json").read_text())
            verificar(r)
            exigir(r["turno"] == pares["F01"][0] and not r["divergencias"], "F01 divergente")
    with tempfile.TemporaryDirectory(dir=Path.home(), prefix="brasa5-par-") as tmp:
        base = Path(tmp)
        (base / "cargo").mkdir()
        (base / "cargo/registry").symlink_to(Path.home() / ".cargo/registry")
        lados = [(d, *preparar(d, pares)) for d in f01_local.preparar(base)]
        if real:
            gravar("inicio-restantes.json", dict(instante=time.time(), ordem=ORDEM[1:]))
        for pos, caso in enumerate(ORDEM[1:], 1):
            for d, cmd, env in (reversed(lados) if pos % 2 else lados):
                executar(d, cmd, env, caso, pares[caso], real)


if __name__ == "__main__":
    main()
