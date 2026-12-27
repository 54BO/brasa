"""Integridade estática da reserva e regressão do diagnóstico aberto, sem Cargo."""
import gzip
import hashlib
import json
import unittest
from collections import Counter
from copy import deepcopy

from bateria import (CAMINHOS, abertos, assinatura, avaliar_turno, conferir,
                     executar, grupos)
from fixtures import sinteticos
from reserva1b import reserva


class Bateria(unittest.TestCase):
    def test_divisao(self):
        a, b = abertos(), reserva()
        conferir(a)
        conferir(b, reserva=True)
        self.assertEqual(assinatura(b), "c7e6d585055b7e7a2b8084254b2a845befa0697dfaa2e106300305285f120c8a")
        self.assertTrue(a.keys().isdisjoint(b))
        textos = {tuple(" ".join(t["texto"].casefold().split()) for t in seq)
                  for cat, seq in (a | b).values()}
        self.assertEqual(len(textos), 160)
        self.assertEqual([a[f"F{i:02}"][1] for i in range(1, 13)], sinteticos()["principal"])
        for novo in [True, False]:
            self.assertEqual(sum(len(g["turnos"]) for g in grupos(a, novo)), 188)
            with self.assertRaises(AssertionError):
                grupos(a | b, novo)

    @classmethod
    def setUpClass(cls):
        dados = gzip.decompress((executar.DOC / "abertos.jsonl.gz").read_bytes())
        assert hashlib.sha256(dados).hexdigest() == "d28757656899fd5b68dab7cee66cd97a08009298200df697ca864955ea031540"
        cls.tracos = [json.loads(s) for s in dados.splitlines()]

    def test_tracos(self):
        casos = abertos()
        esperados = {(v, c, x["id"]): x for v in executar.REVS for c in CAMINHOS
                     for g in grupos(casos, v != "0.4.0") for x in g["turnos"]}
        falhas = Counter()
        for r in self.tracos:
            v, c, x = r["versao"], r["caminho"], r["turno"]
            self.assertEqual(x, esperados.pop((v, c, x["id"])))
            copia = deepcopy(r)
            avaliar_turno(copia)
            self.assertEqual(r, copia)
            self.assertLessEqual(r["chamadas"], 1)
            if r["divergencias"]:
                falhas[v, c] += 1
        self.assertFalse(esperados)
        for v in executar.REVS:
            self.assertEqual([falhas[v, c] for c in CAMINHOS],
                             [16, 16, 16] if v == "0.4.0" else [8, 8, 6])

    def test_1a_preservada(self):
        with gzip.open(executar.DOC / "turnos.jsonl.gz") as arq:
            antigos = {(r["versao"], r["caminho"], r["turno"]["id"]): r
                       for r in map(json.loads, arq) if r["serie"] == "principal"}
        self.assertEqual(len(antigos), 225)
        for r in self.tracos:
            if r["turno"]["id"].startswith("F"):
                antigo = antigos.pop((r["versao"], r["caminho"], r["turno"]["id"]))
                for k in antigo.keys() - {"serie", "primeira", "divergencias"}:
                    self.assertEqual(r[k], antigo[k])
                self.assertTrue(set(antigo["divergencias"]) <= set(r["divergencias"]))
        self.assertFalse(antigos)

    def test_oraculo(self):
        def obter(k):
            r = next(r for r in self.tracos if r["turno"]["id"] == k and not r["divergencias"])
            return deepcopy(r)

        r = obter("M07.1")
        r["depois"]["itens_comprados"][1]["produto"] = "tomate"
        avaliar_turno(r)
        self.assertIn("detalhes", r["divergencias"])
        r = obter("L01.1")
        r["depois"]["rascunhos"][0]["dados"]["compras"][0]["itens"][0]["quantidade"] = 9
        avaliar_turno(r)
        self.assertIn("fatos pendentes", r["divergencias"])
        r = obter("A01.1")
        r.update(chamadas=2, resposta="Anotei")
        r["depois"]["apelidos"].append({})
        avaliar_turno(r)
        self.assertTrue({"segunda chamada", "sucesso falso", "preferências", "mutação"}
                        <= set(r["divergencias"]))


if __name__ == "__main__":
    unittest.main()
