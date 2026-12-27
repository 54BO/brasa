"""Auditar os arquivos de resultado sem rede, consulta a saldo ou credencial."""
from datetime import datetime, timezone
import json
from statistics import median

import bateria
from externa import ORDEM, REGISTRO, verificar


def ler(p):
    return json.loads(p.read_text())


def tabela(cabecalho, linhas):
    print("| " + " | ".join(cabecalho) + " |")
    print("|" + "---|" * len(cabecalho))
    for linha in linhas:
        print("| " + " | ".join(str(c).replace("|", "\\|").replace("\n", " / ") for c in linha) + " |")
    print()


def auditar():
    casos = bateria.abertos()
    assert bateria.assinatura(casos) == bateria.ABERTOS_SHA
    tentativas = {p.name.removesuffix(".tentativa.json"): ler(p)
                  for p in REGISTRO.glob("*.tentativa.json")}
    assert len(tentativas) <= 48 and sum(k.startswith("F01.") for k in tentativas) <= 2
    registros, completo = {}, {}
    anterior = None
    parada = False
    for pos, k in enumerate(ORDEM):
        for v in ("BA" if pos % 2 else "AB"):
            seq = []
            for t in casos[k][1]:
                nome = t["id"] + "-" + v
                p = REGISTRO / (nome + ".json")
                if not p.exists():
                    break
                assert not parada
                r = ler(p)
                assert r["turno"] == {c: t[c] for c in ("id", "texto", "espera")}
                assert r["versao"] == v and r["data"] == "2026-12-21"
                assert r["chamadas"] == int(nome in tentativas)
                if seq:
                    assert r["antes"] == seq[-1]["depois"]
                else:
                    assert not any(r["antes"].values())
                if r["chamadas"]:
                    a = tentativas[nome]
                    assert a["pedido"] == r["contexto"] and a["id"] == nome
                    assert r["contexto"]["mensagem"] == t["texto"] and t["texto"] != "/ultima"
                    assert anterior is None or a["instante"] - anterior >= 60
                    anterior = a["instante"]
                    r["utc"] = datetime.fromtimestamp(anterior, timezone.utc).isoformat(timespec="seconds")
                falhas = r["divergencias"]
                verificar(r)
                assert r["divergencias"] == falhas
                seq.append(r)
                parada = r["parada"]
                if falhas:
                    break
            registros[v, k] = seq
            completo[v, k] = len(seq) == len(casos[k][1])
    sem_retorno = [k for k in tentativas if not (REGISTRO / (k + ".json")).exists()]
    print("# Etapa 5 · resultados reais da Groq Free\n")
    print("A = v0.4.0; B = candidata 2. Tempos em ms. Traços por turno em [rodada-5](rodada-5/). "
          "Pendente indica ausência de observação. Uma recusa conta como falha mesmo sem alteração. "
          "A tabela segue a ordem prevista para os pares. [Análise e recomendação](RESULTADOS-5.md).\n")
    print("Em F02.1-B, `centavos` é a primeira asserção de resultado que falhou: 0 ativos em vez de "
          "9.000. A primeira divergência na interpretação foi a ausência da loja Sul (`local: null`). "
          "O preço de 4.500/kg e o subtotal de 9.000 ficaram no rascunho. Pergunta evitável. "
          "A rodada parou antes de F02.1-A.\n")
    print(f"Tentativas: **{len(tentativas)}/48**. Sem retorno registrado: "
          + (", ".join(sem_retorno) if sem_retorno else "nenhuma") + ".\n")
    totais = []
    for v in "AB":
        seq = [r for k in ORDEM for r in registros[v, k]]
        chamadas = [r for r in seq if r["chamadas"]]
        bons = sum(r["conclusao_correta"] for r in seq)
        dados = [sum(r[c] for r in chamadas) if all(r.get(c) for r in chamadas) else "?"
                 for c in ("entrada", "saida", "total")]
        ms = [r["ia_us"] / 1000 for r in chamadas]
        totais.append([v, f"{bons}/{len(seq)}", len(chamadas), *dados,
                       f"{median(ms):.1f}" if ms else "—",
                       sum(r["resposta"].count("?") for r in seq)])
    tabela(["Versão", "Turnos corretos", "Chamadas", "Entrada", "Saída", "Total",
            "Mediana IA", "Sinais de pergunta"], totais)

    def nota(v, k):
        seq = registros[v, k]
        erro = next((r for r in seq if r["divergencias"]), None)
        if erro:
            return erro["turno"]["id"] + ": " + erro["primeira_divergencia"]
        return "Correto" if completo[v, k] else ("Incompleto" if seq else "Pendente")

    tabela(["Fluxo", "A", "B"], [[k, nota("A", k), nota("B", k)] for k in ORDEM])
    for pos, k in enumerate(ORDEM):
        if not any(registros[v, k] for v in "AB"):
            continue
        print(f"## {k}\n")
        linhas = []
        for v in ("BA" if pos % 2 else "AB"):
            for r in registros[v, k]:
                t = r["turno"]
                e, d = t["espera"], r["depois"]
                esperado = str(e.get("centavos", 0)) + " " + e.get("pergunta", "")
                observado = str(d["centavos"]) + " " + (r["perguntas"][1] or "sem pendência")
                nome = t["id"] + "-" + v
                tokens = "/".join(str(r.get(c, "?")) for c in ("entrada", "saida", "total"))
                linhas.append([f"[{nome}](rodada-5/{nome}.json)", t["texto"], esperado, observado,
                               r["resposta"], tokens if r["chamadas"] else "local, 0",
                               f'{r["ia_us"]/1000:.1f} / {r["turno_us"]/1000:.1f}',
                               ", ".join(r["divergencias"]) or "OK"])
        tabela(["Turno", "Mensagem", "Esperado (cent.)", "Observado (cent.)", "Resposta",
                "Tokens E/S/total", "IA / turno", "Diferenças"], linhas)
        for v in "AB":
            for r in registros[v, k]:
                if r["chamadas"]:
                    print(f'- {r["turno"]["id"]}-{v} · {r["utc"]} · HTTP {r.get("http", "indisponível")} '
                          f'· interpretação final: `{(r.get("conteudo") or "indisponível").replace(chr(10), "")}`')
        print()


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Não usar -O")
    auditar()
