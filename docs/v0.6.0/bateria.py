"""1B: comparar apenas a parte aberta nas três revisões fixas da 1A."""
import gzip
import hashlib
import json
import re
from collections import Counter
from copy import deepcopy

import avaliar
import executar
from casos1b import abertos


COTAS = dict(S=40, L=25, C=25, I=20, M=15, E=15, G=10, A=10)
CAMINHOS = ("http", "validacao", "dominio")
ABERTOS_SHA = "3c7da11d06f8dbd745f29d77c3f4b2c24522da96aac99818dc772171adcd36bc"


def assinatura(casos):
    dados = json.dumps(casos, sort_keys=True, ensure_ascii=False).encode()
    return hashlib.sha256(dados).hexdigest()


def conferir(casos, reserva=False):
    assert __debug__, "Não usar -O"
    cotas = {k: v // 5 * (1 if reserva else 4) for k, v in COTAS.items()}
    assert Counter(cat for cat, seq in casos.values()) == cotas
    for k, (cat, seq) in casos.items():
        assert k.startswith("R") == reserva
        assert len(seq) >= {"C": 2, "E": 2, "G": 4}.get(cat, 1)
        for i, x in enumerate(seq, 1):
            assert x["id"] == f"{k}.{i}" and x["texto"].strip() and x["espera"]
            assert (x["proposta"] is None) == x["texto"].startswith("/")
            assert not x.get("somente_se_pendente")
            e = x["espera"]
            if "detalhes" in e:
                assert e["centavos"] == sum(l["centavos"] for l in e["detalhes"])
            if "centavos" in e:
                assert type(e["centavos"]) is int and e["centavos"] >= 0
            else:
                assert e["pergunta"]


def grupos(casos, novo):
    conferir(casos)
    assert assinatura(casos) == ABERTOS_SHA
    saida = []
    for cat, seq in deepcopy(casos).values():
        for x in seq:
            x["transporte"] = executar.transporte(x["proposta"], novo)
        saida.append(dict(serie=cat, data="2026-12-21", turnos=seq))
    return saida


def avaliar_turno(r):
    # Mantém todas as verificações da 1A, inclusive nos 12 fluxos originais.
    resposta = r["resposta"]
    # A 1A verifica a moeda sem agrupamento. Normalizar só milhares de reais.
    r["resposta"] = re.sub(r"(?<=\d)\.(?=\d{3},\d{2}\b)", "", resposta)
    primeira = avaliar.diagnostico(r)
    r["resposta"] = resposta
    falhas = r["divergencias"]
    d, a = r["depois"], r["antes"]
    t = r["turno"]
    e = t["espera"]
    itens = d["itens_comprados"]
    compras = d["compras_ativas"]
    sucesso = resposta.startswith(("Anotei", "Corrigi"))

    def exigir(ok, msg):
        if not ok and msg not in falhas:
            falhas.append(msg)

    gravar = "linhas" in e or "detalhes" in e
    exigir(bool(resposta.strip()), "sem resposta")
    exigir(sucesso == gravar, "sem confirmação" if gravar else "sucesso falso")
    exigir(len(d["rascunhos"]) == int("pergunta" in e), "rascunhos")
    for campo in ("apelidos", "distintos", "confirmacoes", "sugestoes_produto"):
        exigir(a[campo] == d[campo], "preferências")
    if not gravar:
        for campo in ("itens_comprados", "compras_ativas", "locais"):
            exigir(a[campo] == d[campo], "mutação ativa")
    if e.get("cancelar"):
        exigir(not r["chamadas"] and "cancel" in resposta.lower(), "cancelamento")
    if "pergunta" in e and d["rascunhos"]:
        ras = d["rascunhos"][0]
        pendentes = [[c["local"], i["produto"], i["quantidade"], i["unidade"], i["preco"]]
                     for c in ras["dados"]["compras"] for i in c["itens"]]
        esperado = e.get("lote_pendente") or [[e[k] for k in
                    ("local", "produto", "quantidade", "unidade", "preco")]]
        exigir(pendentes == esperado, "fatos pendentes")
        if not e.get("preservar"):
            exigir(ras["pergunta"] in resposta, "resposta")
    if gravar:
        linhas = e.get("detalhes", [e])
        if t["id"] == "F11.2":
            linhas = [dict(e, quantidade=2, centavos=16000), dict(e, quantidade=3, centavos=24000)]
        esperado = Counter((l["local"], l["produto"], l["quantidade"], l["unidade"],
                            l["centavos"], r["data"]) for l in linhas)
        observado = Counter((i["estabelecimento"], i["produto"], i["quantidade"], i["unidade"],
                             i["subtotal_centavos"], i["data_compra"]) for i in itens)
        exigir(esperado == observado, "detalhes")
        lojas = Counter()
        for l in linhas:
            lojas[l["local"]] += l["centavos"]
        exigir(Counter(lojas.items()) == Counter((c["dados"]["local"], c["total_centavos"])
                                                  for c in compras), "totais por loja")
        reais = f'{e["centavos"] // 100:,}'.replace(",", ".")
        exigir(f'R$ {reais},{e["centavos"] % 100:02}' in resposta, "resumo")
        if e.get("original"):
            exigir(itens[:1] == a["itens_comprados"], "original")
    if falhas and not primeira:
        primeira = dict(etapa="estado/resposta", classe="persistência", detalhe=falhas[0])
    r["primeira"] = primeira


def analisar(base, casos):
    resumo = {}
    with (base / "abertos.jsonl").open("x") as out:
        for v in executar.REVS:
            esperados = grupos(casos, v != "0.4.0")
            ordem = [(g["serie"], caminho, x) for g in esperados
                     for caminho in CAMINHOS for x in g["turnos"]]
            pares = {}
            with (base / v / "saida.jsonl").open() as entrada:
                for linha, (cat, caminho, x) in zip(entrada, ordem, strict=True):
                    r = json.loads(linha)
                    assert (r["serie"], r["caminho"], r["turno"]) == (cat, caminho, x)
                    assert "nao_executado" not in r
                    if caminho != "dominio":
                        par = [r[k] for k in ("antes", "depois", "chamadas", "contexto", "resposta", "leitura")]
                        assert pares.setdefault(x["id"], par) == par
                    r["versao"] = v
                    avaliar_turno(r)
                    k = x["id"].split(".")[0]
                    chave = (v, caminho, k)
                    resumo.setdefault(chave, "OK")
                    if resumo[chave] == "OK" and r["divergencias"]:
                        resumo[chave] = x["id"] + " " + r["divergencias"][0]
                    print(json.dumps(r, ensure_ascii=False, separators=(",", ":")), file=out)
    dados = (base / "abertos.jsonl").read_bytes()
    (base / "abertos.jsonl.gz").write_bytes(gzip.compress(dados, mtime=0))
    print("JSONL", hashlib.sha256(dados).hexdigest())
    with (base / "ABERTOS.md").open("x") as out:
        print("# 1B · primeira divergência por cenário aberto\n", file=out)
        print("OK: todos os turnos atendidos. H e V coincidem. D: domínio. "
              "[Critérios](BASELINE.md) · [Traços](abertos.jsonl.gz)\n", file=out)
        print("| ID | Categoria | A H/V | A D | B H/V | B D | C H/V | C D |", file=out)
        print("|" + "---|" * 8, file=out)
        for k, (cat, _) in sorted(casos.items()):
            vals = []
            for v in executar.REVS:
                assert resumo[v, "http", k] == resumo[v, "validacao", k]
                vals.extend([resumo[v, "http", k], resumo[v, "dominio", k]])
            print("| " + " | ".join([k, cat, *vals]) + " |", file=out)
    for v in executar.REVS:
        for caminho in CAMINHOS:
            ok = Counter(cat for k, (cat, _) in casos.items() if resumo[v, caminho, k] == "OK")
            print(v, caminho, ok.total(), ok)


def executar_abertos():
    casos = abertos()
    conferir(casos)
    print("Abertos", assinatura(casos))
    base = executar.extrair()
    for v in executar.REVS:
        dest = base / v
        executar.instrumentar(dest)
        (dest / "entrada.json").write_text(json.dumps(grupos(casos, v != "0.4.0"), ensure_ascii=False))
        executar.cargo(dest, "test --locked -q sonda::comparar -- --exact")
    analisar(base, casos)


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Remova -O para habilitar as verificações")
    executar_abertos()
