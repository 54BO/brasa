"""Oráculo independente das funções Rust. Divergências históricas são resultados."""
import json
import gzip
import hashlib
from collections import Counter


def pergunta(estado):
    if not estado["rascunhos"]:
        return None
    r = estado["rascunhos"][0]
    q = r["dados"]["pergunta"]
    if q == "Dados" and "onde comprou" in r["pergunta"]:
        return "Loja"
    return next(iter(q)) if isinstance(q, dict) else q


def comparar(r):
    a, d, x = r["antes"], r["depois"], r["turno"]
    e = x["espera"]
    itens = d["itens_comprados"]
    falhas = []

    def exigir(ok, motivo):
        if not ok:
            falhas.append(motivo)

    exigir(r["chamadas"] <= 1, "segunda chamada")
    exigir(sum(c["total_centavos"] for c in d["compras_ativas"]) == d["centavos"], "views")
    exigir(d["centavos"] == e.get("centavos", 0), "centavos")
    if e.get("bloquear") or e.get("preservar"):
        exigir(a == d, "mutação")
        exigir(not r["resposta"].startswith(("Anotei", "Corrigi")), "sucesso falso")
    if e.get("local_sem_ia"):
        exigir(not r["chamadas"] and "não há compras" in r["resposta"], "consulta")
    exigir(pergunta(d) == e.get("pergunta"), "pergunta")
    if "pergunta" in e and "quantidade" in e:
        exigir(not itens and not d["compras_ativas"], "gravação precoce")
        if d["rascunhos"]:
            c = d["rascunhos"][0]["dados"]["compras"][0]
            exigir(c["local"] == e["local"], "loja pendente")
            for campo in ["produto", "quantidade", "unidade", "preco"]:
                exigir(c["itens"][0][campo] == e[campo], campo + " pendente")
        if not e.get("preservar") and d["rascunhos"]:
            exigir(d["rascunhos"][0]["pergunta"] in r["resposta"], "resposta")
    if "linhas" in e:
        exigir(len(itens) == e["linhas"], "linhas")
        if "lojas" in e:
            exigir({i["estabelecimento"]: i["subtotal_centavos"] for i in itens}
                   == e["lojas"], "escopo")
        else:
            exigir(sum(i["quantidade"] for i in itens) == e["quantidade"], "quantidade")
            exigir(len(d["compras_ativas"]) == 1, "compras")
            for i in itens:
                exigir(i["estabelecimento"] == e["local"], "loja")
                exigir(i["produto"] == e["produto"], "produto")
                exigir(i["unidade"] == e["unidade"], "unidade")
                exigir(i["data_compra"] == r["data"], "data")
            if e.get("original"):
                exigir(itens[:1] == a["itens_comprados"], "original")
            moeda = f'{e["centavos"] // 100},{e["centavos"] % 100:02}'
            exigir(moeda in r["resposta"] and d["centavos"] == e["centavos"], "resumo")
    return falhas


def diagnostico(r):
    falhas = comparar(r)
    serie = r["serie"]
    erro = r["erro"]
    a, d = r["antes"], r["depois"]
    q = pergunta(a)
    r["perguntas"] = [q, pergunta(d)]
    r["repetiu"] = bool(q and a["rascunhos"][0]["pergunta"] in r["resposta"])
    r["divergencias"] = falhas
    if erro:
        etapa = "leitura interna" if r["caminho"] == "dominio" else "adaptador"
        if "formato(" in erro or "unknown field" in erro or "invalid type" in erro:
            classe = "formato"
        elif "alvo" in erro or "linha" in erro or "duvida" in erro or "mutacao" in erro:
            classe = "intenção"
        elif "error sending" in erro or "timed out" in erro:
            classe = "falha técnica"
        else:
            classe = "evidência"
    elif not falhas and not r["turno"]["espera"].get("bloquear"):
        return None
    elif "views" in falhas:
        etapa, classe = "estado", "persistência"
    elif any(k == "conferir" and v["antes"]["base"] == "medida"
             and v["depois"]["base"] == "item" for k, v in r["eventos"]):
        etapa, classe = "conferir (base alterada)", "conflito financeiro"
    elif any(k == "conferir" and v["erro"] for k, v in r["eventos"]):
        etapa, classe = "conferir (conversa)", "evidência"
    elif d["itens_comprados"] and ("centavos" in falhas or "escopo" in falhas):
        etapa, classe = "domínio", "conflito financeiro"
    elif serie in ("contradicao", "troca_escopo", "adicao_negada", "segunda_conferencia"):
        etapa, classe = "domínio", "conflito financeiro"
    elif falhas == ["resumo"]:
        etapa, classe = "resposta", "conflito financeiro"
    else:
        etapa, classe = "conversa", "intenção"
    return dict(etapa=etapa, classe=classe, detalhe=erro or (falhas[0] if falhas else r["resposta"]))


def relatar(base, versoes):
    with (base / "turnos.jsonl").open("x") as out:
        for versao in versoes:
            rows = [json.loads(s) for s in (base / versao / "saida.jsonl").read_text().splitlines()]
            totais = Counter()
            pares = {}
            for r in rows:
                x, caminho = r["turno"], r["caminho"]
                r["versao"] = versao
                if "nao_executado" in r:
                    out.write(json.dumps(r, ensure_ascii=False) + "\n")
                    continue
                r["primeira"] = diagnostico(r)
                if caminho != "dominio":
                    chave = (r["serie"], x["id"])
                    par = [r[k] for k in ("antes", "depois", "chamadas", "contexto", "resposta", "leitura")]
                    assert pares.setdefault(chave, par) == par, chave
                if caminho == "http":
                    totais[(r["serie"], bool(r["erro"]), bool(r["divergencias"]))] += 1
                out.write(json.dumps(r, ensure_ascii=False, separators=(",", ":")) + "\n")
            print(versao, totais)
    dados = (base / "turnos.jsonl").read_bytes()
    (base / "turnos.jsonl.gz").write_bytes(gzip.compress(dados, mtime=0))
    print("SHA-256 JSONL:", hashlib.sha256(dados).hexdigest())
    matriz(base)


def matriz(base):
    linhas = {}
    siglas = {"formato": "F", "evidência": "E", "intenção": "I",
              "conflito financeiro": "C", "persistência": "P", "falha técnica": "T"}
    for s in (base / "turnos.jsonl").read_text().splitlines():
        r = json.loads(s)
        chave = (r["serie"], r["turno"]["id"])
        celulas = linhas.setdefault(chave, {})
        if "nao_executado" in r:
            celula = "–"
        else:
            celula = "!" if r["divergencias"] else "="
            if r["primeira"]:
                celula += siglas[r["primeira"]["classe"]]
            celula += " " + str(r["depois"]["centavos"])
            if q := r["perguntas"][1]:
                celula += "/" + q
            if r["repetiu"]:
                celula += "*"
            if not r["chamadas"]:
                celula += " L"
        celulas[r["versao"], r["caminho"]] = celula
    with (base / "MATRIZ.md").open("x") as out:
        print("""# Etapa 1A · comparação por turno

`=` atende o oráculo do turno; `!` diverge. F formato, E evidência, I intenção,
C conflito financeiro, P persistência, T falha técnica. Uma recusa pode proteger
o estado esperado (`=F`, por exemplo). Centavos ativos / pergunta persistida;
`*` repete a frase anterior, `L` resolução local sem extrator. `–` continuação
condicional dispensada; `·` esquema não aplicável. H HTTP, V validação, D domínio.
O domínio de “adaptado” é o mesmo controle interno de “original”.
Veja [método e limites](BASELINE.md) e [traços](turnos.jsonl.gz).
""", file=out)
        for grupo in ("principal", "variantes", "original", "adaptado"):
            print(f"\n## {grupo}\n", file=out)
            print("| Série | ID | A H | A V | A D | B H | B V | B D | C H | C V | C D |", file=out)
            print("|" + "---|" * 11, file=out)
            for (serie, k), celulas in linhas.items():
                if grupo != (serie if serie in ("principal", "original", "adaptado") else "variantes"):
                    continue
                valores = [celulas.get((v, c), "·") for v in ("0.4.0", "0.5.0", "0.5.1")
                           for c in ("http", "validacao", "dominio")]
                print("| " + " | ".join([serie, k, *valores]) + " |", file=out)
