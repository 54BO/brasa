"""Etapa 5: conferir pares e orçar a partir dos artefatos fictícios da 1A."""
import gzip
import hashlib
import json
from pathlib import Path


PASTA = Path(__file__).resolve().parent
JANELAS = (
    ("F01", "F02", "F03", "F06"),
    ("F04", "F05"),
    ("F07", "F10", "F11"),
    ("F08", "F12", "F09"),
)
POR_CHAMADA = 4_000
# Histórico de OPERACAO.md. Não informa a disponibilidade atual.
DIA = (100, 200_000)
MINUTO = (10, 8_000)


def conferir(condicao, mensagem):
    if not condicao:
        raise SystemExit(f"Ensaio bloqueado: {mensagem}")


def principais(arquivo, assinatura, campo, valor):
    dados = gzip.decompress((PASTA / arquivo).read_bytes())
    conferir(hashlib.sha256(dados).hexdigest() == assinatura, arquivo)
    casos = {}
    for r in map(json.loads, dados.splitlines()):
        if (r[campo], r["serie"], r["caminho"]) != (valor, "principal", "http"):
            continue
        t = r["turno"]
        caso, numero = t["id"].split(".")
        seq = casos.setdefault(caso, [])
        conferir(r["data"] == "2026-12-21" and int(numero) == len(seq) + 1, t["id"])
        local = t["texto"] == "/ultima"
        conferir(local == (t["id"] == "F12.2") == t["espera"].get("local_sem_ia", False), t["id"])
        conferir(0 <= r["chamadas"] <= int(not local), t["id"])
        seq.append((t["texto"], t["espera"], r["chamadas"]))
    return casos


def main():
    a = principais("turnos.jsonl.gz",
                   "2bc6d64e62ea3a0d94f708c5ba34aaffd07172c81b435ef083164c139d1a68e3",
                   "versao", "0.4.0")
    b = principais("candidata.jsonl.gz",
                   "aff60c0d165284589b5de71b5ff544aad0c82179b54a4af4df34aa72e2604239",
                   "bateria", "1A")
    ordem = [caso for janela in JANELAS for caso in janela]
    ids = [f"F{i:02}" for i in range(1, 13)]
    conferir(sorted(ordem) == sorted(a) == sorted(b) == ids, "IDs dos pares")
    reserva = tuple((3 * limite + 3) // 4 for limite in DIA)
    teto_dia = min(DIA[0] - reserva[0], (DIA[1] - reserva[1]) // POR_CHAMADA)
    print("Sem rede. Autorizado: 0 chamadas, 0 tokens. Cota histórica ilustrativa.")
    print("Reserva mínima (chamadas, tokens): dia", reserva,
          "minuto", (MINUTO[0] - 1, MINUTO[1] - POR_CHAMADA))
    total = turnos = 0
    for numero, janela in enumerate(JANELAS, 1):
        teto = 0
        for caso in janela:
            textos = []
            for x, y in zip(a[caso], b[caso], strict=True):
                conferir(x[:2] == y[:2], f"texto ou expectativa em {caso}")
                textos.append(x[0])
                turnos += 1
                if x[0] != "/ultima":
                    teto += 2
            print(caso, " → ".join(textos))
        conferir(teto <= teto_dia, f"janela {numero} excede a parcela diária")
        print(f"Janela {numero}: até {teto} chamadas, {teto * POR_CHAMADA} tokens")
        total += teto
    conferir((turnos, total) == (25, 48), "tamanho da amostra")
    print(f"{len(ordem)} pares, {turnos} turnos por versão: até {total} chamadas, "
          f"{total * POR_CHAMADA} tokens")
    for nome, casos in (("0.4.0", a), ("candidata 2", b)):
        simuladas = sum(n for seq in casos.values() for _, _, n in seq)
        print(f"{nome}: {simuladas} interpretações simuladas anteriormente")


if __name__ == "__main__":
    main()
