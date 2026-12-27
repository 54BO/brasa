"""Propostas sintéticas deliberadas. Nenhum preenchimento semântico no histórico."""
import hashlib
import json
import unicodedata
from copy import deepcopy


def alertas(x):
    def chave(s):
        letras = unicodedata.normalize("NFD", s.lower())
        return " ".join("".join(c for c in letras if not unicodedata.combining(c)).split())

    v = x["proposta"]
    riscos = set()
    for c in v["compras"]:
        if v["acao"] == "nova" and c["alvo"] is not None:
            riscos.add("alvo")
        if (c["total_informado"] is None) != (c["evidencia_total"] is None):
            riscos.add("total")
        for i in c["itens"]:
            if chave(i["trecho"]) not in chave(x["texto"]):
                riscos.add("trecho")
            if (i["base"] == "medida") != (i["cotacao"] is not None):
                riscos.add("cotacao")
    return sorted(riscos)


def historico(pasta):
    def ler(nome, sha):
        dados = (pasta / nome).read_bytes()
        assert hashlib.sha256(dados).hexdigest() == sha
        return json.loads(dados)

    matriz = ler("casos.json", "3db1e38fa7424a23eedab548560f28860c1041dc46d3ca3da57dea89e8949dfc")
    originais = ler("extracoes-groq.json", "54f2d976597be03f0aac85ae193f70d8045a739cfb0287cc010519bf2aa4715a")
    saldos = [9975, 9975, 9975, 9975, 15000, "Produto", 22450, 3870, 2495,
              123456, 6500, "Produto", 9000, 0, 0, 8000, 14000, 18000, 12300,
              9180, "Animal", "Base", 3500, 12000, 3870, 3870, 3870, 3870,
              123456, 123456, "Base"]
    grupos = {}
    for m, saldo in zip(matriz["mensagens"] + matriz["retestes"], saldos, strict=True):
        k = m["id"]
        grupos.setdefault(m["conversa"], []).append(dict(
            id=k, texto=m["mensagem"], proposta=originais[k],
            espera={"centavos": saldo} if isinstance(saldo, int) else {"pergunta": saldo}))
    assert len(originais) == 31
    todos = [x for seq in grupos.values() for x in seq]
    assert sum(x["proposta"]["acao"] == "nova" for x in todos) == 27
    assert sum("alvo" in alertas(x) for x in todos) == 20
    assert sum(bool(alertas(x)) for x in todos) == 21
    return list(grupos.values())


def nova(texto, loja, produto, q, espera, preco=None, base=None, unidade="kg"):
    item = dict(trecho=texto, produto=produto, quantidade=q, unidade=unidade,
                preco=preco, base=base, cotacao="kg" if base == "medida" else None)
    return dict(texto=texto, espera=espera,
                proposta=dict(acao="nova", compras=[dict(local=loja, itens=[item])]))


def mudar(texto, espera, acao="completar", loja=None, **campos):
    itens = []
    if campos:
        linha = None if campos.get("operacao") == "adicionar" else 1
        itens.append(dict(trecho=texto, linha=linha, **campos))
    return dict(texto=texto, espera=espera,
                proposta=dict(acao=acao, compras=[dict(alvo=1, local=loja, itens=itens)]))


def falta(pergunta, loja, produto, quantidade, preco=None, unidade="kg"):
    return dict(pergunta=pergunta, local=loja, produto=produto, quantidade=quantidade,
                unidade=unidade, preco=preco)


def salvo(centavos, q, loja="Sul", produto="picanha", unidade="kg"):
    return dict(centavos=centavos, linhas=1, quantidade=q, local=loja,
                produto=produto, unidade=unidade)


def sinteticos():
    sul, mercado, p, c = "Sul", "Mercado Sul", "picanha", "costela"
    kg = dict(base="medida", cotacao="kg")
    peso = nova("Comprei 7 quilos de costela hoje no Mercado Sul", mercado, c, 7,
                falta("Preco", mercado, c, 7))
    peso["proposta"]["compras"][0]["data"] = "2026-12-21"
    pend = nova("No Sul 2 kg de picanha", sul, p, 2, falta("Preco", sul, p, 2))
    inicial = nova("2 kg de picanha no Sul a 80/kg", sul, p, 2, salvo(16000, 2), 8000, "medida")
    manter = dict(pend["espera"], preservar=True)
    fluxos = [
        [nova("No Sul, 2 kg de picanha por 150", sul, p, 2, salvo(15000, 2), 15000, "item")],
        [nova("Peguei 2kg de vazio no Sul a 45 o quilo", sul, "vazio", 2,
              salvo(9000, 2, sul, "vazio"), 4500, "medida")],
        [peso, mudar("foi 35 reais o quilo, de boi", salvo(24500, 7, mercado, "costela bovina"),
                     preco=3500, produto="costela de boi", **kg)],
        [peso, mudar("30 o quilo", falta("Animal", mercado, c, 7, 3000), preco=3000, **kg),
         mudar("de boi", salvo(21000, 7, mercado, "costela bovina"), produto="costela de boi")],
        [pend, mudar("foi 89", falta("Base", sul, p, 2, 8900), preco=8900, base="incerta"),
         mudar("o quilo", salvo(17800, 2), **kg)],
        [pend, mudar("foi 89 o quilo, mas eram 3 e meio", salvo(31150, 3.5),
                     preco=8900, quantidade=3.5, **kg)],
        [nova("Na Loja 2 comprei 3 pacotes de pão de alho", "Loja 2", "pão de alho", 3,
              falta("Preco", "Loja 2", "pão de alho", 3, unidade="pacote"), unidade="pacote"),
         mudar("12,90 cada", salvo(3870, 3, "Loja 2", "pão de alho", "pacote"),
               preco=1290, base="unidade")],
        [nova("2 kg de picanha por 160", None, p, 2, falta("Loja", None, p, 2, 16000), 16000, "item"),
         mudar("foi no Mercado Sul", salvo(16000, 2, mercado), loja=mercado)],
        [nova("No Nacional 2 kg de picanha, preço por kg 80 reais", "Nacional", p, 2,
              salvo(16000, 2, "Nacional"), 8000, "medida")],
        [inicial, mudar("corrige, eram 3 kg, não mais 2", salvo(24000, 3), "corrigir",
                        quantidade=3, unidade="kg")],
        [inicial, mudar("peguei mais 3 kg de picanha pelo mesmo preço",
                        dict(salvo(40000, 5), linhas=2, original=True), "corrigir",
                        produto=p, quantidade=3, unidade="kg", operacao="adicionar")],
        [pend, dict(texto="/ultima", proposta=None, espera=dict(manter, local_sem_ia=True)),
         dict(texto="não entendi", proposta={"acao": "outra", "compras": []}, espera=manter),
         mudar("80 o quilo", salvo(16000, 2), preco=8000, **kg)],
    ]
    saida = {"principal": fluxos}

    def variante(nome, n, turno, ate=None):
        seq = deepcopy(fluxos[n-1][:ate])
        saida[nome] = [seq]
        x = seq[turno-1]
        v = x["proposta"]
        compra = v["compras"][0]
        return x, v, compra, compra["itens"][0]

    for nome in ("alvo", "sem_preco", "contradicao", "formato", "expressao"):
        x, v, a, i = variante(nome, 1, 1)
        if nome == "alvo":
            a["alvo"] = 1
        elif nome == "sem_preco":
            i["preco"] = None
        elif nome == "expressao":
            x["texto"] = i["trecho"] = "Comprei no Sul, 2 kg de picanha por 150, pode anotar?"
        else:
            i["preco"] = 15100 if nome == "contradicao" else "15000"
            x["espera"] = dict(bloquear=True, centavos=0)
    for nome in ("abreviado", "duvida", "redundante", "combinado"):
        x, v, a, i = variante(nome, 3, 1, 1)
        if nome in ("abreviado", "combinado"):
            i["trecho"] = "7 kg de costela"
        if nome in ("duvida", "combinado"):
            v["duvida"] = "valor"
        if nome in ("redundante", "combinado"):
            a["alvo"] = 1
    x, v, a, i = variante("sem_referencia", 5, 2)
    a["alvo"] = i["linha"] = None
    x, v, a, i = variante("segunda_conferencia", 1, 1)
    # Recorte coerente, mas outro valor no restante da mesma mensagem.
    x["texto"] += ", paguei 160 reais"
    x["espera"] = dict(bloquear=True, centavos=0)
    x, v, a, i = variante("adicao_negada", 10, 2)
    i.update(operacao="adicionar", linha=None)
    x["espera"] = dict(bloquear=True, centavos=16000)
    x, v, a, i = variante("historico_fin01", 10, 2)
    x["texto"] = i["trecho"] = "Corrige, eram 3 kg de picanha por 80 o kg, não mais 2."
    i.update(produto=p, preco=8000, **kg)
    x, v, a, i = variante("sem_especie", 3, 2)
    del i["produto"]
    x, v, a, i = variante("formato_pendente", 5, 2, 2)
    i["preco"] = "8900"
    x["espera"] = manter
    # Duas respostas válidas com referência omitida pelo extrator, depois recuperação.
    x, v, a, i = variante("repeticao", 5, 2, 2)
    a["alvo"] = i["linha"] = None
    x["texto"] = i["trecho"] = "foi 89 o quilo"
    i.update(kg)
    x["espera"] = salvo(17800, 2)
    seq = saida["repeticao"][0]
    seq.extend([deepcopy(x), mudar("89 o quilo", salvo(17800, 2), preco=8900, **kg)])
    for t in seq[2:]:
        t["somente_se_pendente"] = True
    x, v, a, i = variante("escopo", 10, 2)
    a["alvo"] = i["linha"] = None
    x["texto"] = i["trecho"] = "corrige, eram 3 kg de picanha"
    i["produto"] = p
    x["espera"] = dict(bloquear=True, centavos=23000)
    antes = saida["escopo"][0][0]
    outro = nova("no Norte 1 kg de picanha por 70", "Norte", p, 1, {}, 7000, "item")
    antes["texto"] += " e " + outro["texto"]
    antes["proposta"]["compras"].extend(outro["proposta"]["compras"])
    antes["espera"] = dict(centavos=23000, linhas=2, lojas={"Sul": 16000, "Norte": 7000})
    saida["troca_escopo"] = [[deepcopy(antes)]]
    x = saida["troca_escopo"][0][0]
    a, b = x["proposta"]["compras"]
    a["local"], b["local"] = b["local"], a["local"]
    x["espera"] = dict(bloquear=True, centavos=0)
    for nome, grupos in saida.items():
        for n, seq in enumerate(grupos, 1):
            for j, turno in enumerate(seq, 1):
                # Cada ocorrência tem ID próprio, mesmo com início compartilhado.
                seq[j-1] = dict(turno, id=f"F{n:02}.{j}" if nome == "principal" else f"{nome}.{j}")
    return saida
