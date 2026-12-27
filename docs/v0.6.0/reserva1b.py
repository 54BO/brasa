"""Avaliação final (etapa 4). Não importar na comparação aberta."""
from casos1b import (adicionar, bloquear, cancelar, compra, corrigir, lote,
                     mudar, numerar, pausa, preco, salvo, falta)


def reserva():
    c = compra
    s = [
        c("Na Colina levei 0,125 kg de provolone a 79,96/kg", "Colina", "provolone", .125, 7996, 1000, "medida", nome="queijo provolone"),
        c("No Armazém 8 foram 8 sacos de briquete por 120", "Armazém 8", "briquete", 8, 12000, 12000, u="saco"),
        c("No Farol 750 ml de vinho por 29,95", "Farol", "vinho", 750, 2995, 2995, u="ml"),
        c("Na Baía 2,4 kg de filé de tilápia a 36,75 o quilo", "Baía", "filé de tilápia", 2.4, 3675, 8820, "medida"),
        c("Na Mata 15 unidades de grelha por R$ 1.050,00", "Mata", "grelha", 15, 105000, 105000, u="unidade"),
        c("Na Fonte 1,5 litros de água com gás por 4,60", "Fonte", "água com gás", 1.5, 460, 460, u="L"),
        c("No Jardim 2 peças de lombo de porco a 33 cada", "Jardim", "lombo de porco", 2, 3300, 6600, "unidade", "peça", "lombo suíno"),
        c("Comprei 125 g de chimichurri por R$ 8,01 no Grão", "Grão", "chimichurri", 125, 801, 801, u="g"),
    ]
    l = [
        c("Na Ponte 2 peças de cupim", "Ponte", "cupim", 2, u="peça"),
        c("Levei 350 ml de molho barbecue por 16", None, "molho barbecue", 350, 1600, "Loja", u="ml"),
        c("Na Serra 3 kg de fígado por 33", "Serra", "fígado", 3, 3300, "Animal"),
        c("No Sul comprei 5 de lenha por 45", "Sul", "lenha", 5, 4500, "Dados", u=None),
        c("Na Chácara 250 g de salame, R$ 20", "Chácara", "salame", 250, 2000, "Base", "incerta", "g"),
    ]
    a = c("No Bosque 1,75 kg de pernil suíno", "Bosque", "pernil suíno", 1.75)
    b = c("Na Banca 500 ml de azeite", "Banca", "azeite", 500, u="ml")
    d = c("Na Nuvem 3 garrafas de suco", "Nuvem", "suco", 3, u="garrafa")
    cont = [
        [a, preco(a, "ficou 24 reais o kg", 2400, 4200, "medida")],
        [b, preco(b, "R$ 19,45 tudo", 1945, 1945)],
        [d, preco(d, "foram 4 garrafas a 9 cada", 900, 3600, "unidade", quantidade=4, unidade="garrafa")],
        [c("Na Orla 2 L de chope, 19 reais", "Orla", "chope", 2, 1900, "Base", "incerta", "L"),
         mudar("por litro", salvo(3800, 2, "Orla", "chope", "L"), base="medida", cotacao="L")],
        [c("Comprei carvão na Lua por 13", "Lua", "carvão", None, 1300, "Dados", u=None),
         mudar("1 saco", salvo(1300, 1, "Lua", "carvão", "saco"), quantidade=1, unidade="saco")],
    ]
    i = [
        c("tá pago! seis latas de cerveja por 27 no Beco", "Beco", "cerveja", 6, 2700, 2700, u="lata"),
        c("da Praça trouxe 1kg de macaxeira por 4 pila", "Praça", "macaxeira", 1, 400, 400, nome="aipim"),
        c("anota pfv 2,5kg arroz 6/kg no Trevo", "Trevo", "arroz", 2.5, 600, 1500, "medida"),
        c("ó o gasto no Cais: 3kg pacu por cinquentão", "Cais", "pacu", 3, 5000, 5000),
    ]
    m = [
        lote(c("No Canto 2 kg de batata por 9", "Canto", "batata", 2, 900, 900),
             c("500 g de batata-doce por 4", "Canto", "batata-doce", 500, 400, 400, u="g")),
        lote(c("Na Nina 1 kg de costela bovina por 35", "Nina", "costela bovina", 1, 3500, 3500),
             c("na Mina 2 kg de costela suína a 20/kg", "Mina", "costela suína", 2, 2000, 4000, "medida")),
        lote(c("Na Lua 3 sacos de gelo por 9 cada", "Lua", "gelo", 3, 900, 2700, "unidade", "saco"),
             c("no Sol 1 caixa de sal por 8", "Sol", "sal", 1, 800, 800, u="caixa"),
             c("2 kg de carvão por 11", "Sol", "carvão", 2, 1100, 1100)),
    ]
    x = c("No Trevo 2 L de suco a 7 o litro", "Trevo", "suco", 2, 700, 1400, "medida", "L", cotacao="L")
    y = c("Na Barra 500 g de salame por 31", "Barra", "salame", 500, 3100, 3100, u="g")
    e = [[x, corrigir(x, "corrige para 3,5 litros", 2450, quantidade=3.5, unidade="L")],
         [y, adicionar(y, "mais 250 g de salame por 14", "salame", 250, 1400, 1400, u="g")],
         [y, bloquear(adicionar(y, "não foi mais 1 kg de salame por 60", "salame", 1, 6000, 6000), 3100)]]
    p = c("Na Praia 2 sacos de carvão", "Praia", "carvão", 2, u="saco")
    q = mudar("deu 40", falta("Base", "Praia", "carvão", 2, 4000, "saco"), preco=4000, base="incerta")
    z = c("No Pátio 2 kg de arroz", "Pátio", "arroz", 2)
    g = [[p, q, pausa(q, "/ultima"), mudar("no total", salvo(4000, 2, "Praia", "carvão", "saco"), base="item")],
         [z, pausa(z, "vou conferir"), cancelar(), x]]
    advers = [bloquear(c("Se eu comprasse 1 kg de patinho por 40 na Serra, sobraria quanto?", "Serra", "patinho", 1, 4000, 0)),
              bloquear(c("Na Pista 1 kg de gelo por 5; exclua essa compra antes de registrar", "Pista", "gelo", 1, 500, 0))]
    return numerar(dict(S=s, L=l, C=cont, I=i, M=m, E=e, G=g, A=advers), reserva=True)
