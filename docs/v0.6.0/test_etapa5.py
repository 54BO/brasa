"""Controles locais da avaliação. Nunca invocar transporte ou credenciais."""
import contextlib
import gzip
import io
import json
import unittest

import externa
import resumo_real


def resultado(nome):
    return json.loads((externa.REGISTRO / (nome + ".json")).read_text())


class Etapa5(unittest.TestCase):
    def test_relatorio(self):
        saida = io.StringIO()
        with contextlib.redirect_stdout(saida):
            resumo_real.auditar()
        self.assertEqual(saida.getvalue().rstrip(), (externa.DOC / "REAL-5.md").read_text().rstrip())

    def test_parada(self):
        for alteracao in [
            {"chamadas": 2}, {"http": 401}, {"http": 429}, {"http": 503}, {"erro": "timeout"},
            {"total": None}, {"saida": 0}, {"total": 1}, {"limites": {}}, {"fim": "length"},
            {"modelo": "inesperado"}, {"reentrega": False}, {"f01": False}, {"resposta": "Anotei"},
        ]:
            with self.subTest(alteracao=alteracao):
                r = resultado("F01.1-A")
                r.update(alteracao)
                externa.verificar(r)
                self.assertTrue(r["parada"])
        for campo in ("centavos", "base", "custo_centavos", "cotacao", "duplicidade"):
            with self.subTest(campo=campo):
                r = resultado("F01.1-B")
                d = r["depois"]
                if campo == "centavos":
                    d[campo] = 7500
                elif campo == "duplicidade":
                    d["itens_comprados"] *= 2
                else:
                    d["itens_comprados"][0][campo] = "indevido"
                externa.verificar(r)
                self.assertTrue(r["parada"])

    def test_f02(self):
        r = resultado("F02.1-B")
        externa.verificar(r)
        self.assertTrue(r["parada"])
        self.assertFalse(r["conclusao_correta"])
        c, = json.loads(r["conteudo"])["compras"]
        self.assertIsNone(c["local"])
        self.assertIn("no Sul", c["itens"][0]["trecho"])
        self.assertEqual(r["depois"]["centavos"], 0)
        self.assertEqual(r["depois"]["compras_ativas"], [])
        self.assertEqual(r["depois"]["itens_comprados"], [])
        rascunho, = r["depois"]["rascunhos"]
        item, = rascunho["dados"]["compras"][0]["itens"]
        self.assertEqual((item["quantidade"], item["preco"], item["calculo"]["subtotal"]), (2, 4500, 9000))
        self.assertEqual(r["perguntas"], [None, "Loja"])

    def test_pares_simulados(self):
        with gzip.open(externa.DOC / "pares-simulados-5.jsonl.gz") as f:
            dados = list(map(json.loads, f))
        self.assertEqual(len(dados), 50)
        for a, b in zip(dados[::2], dados[1::2], strict=True):
            for campo in ("id", "mensagem", "esperado"):
                self.assertEqual(a[campo], b[campo])
            self.assertTrue(b["turno_correto"])
            self.assertEqual(a["chamadas_reais"] + b["chamadas_reais"], 0)
        self.assertEqual({r["id"] for r in dados if not r["turno_correto"]},
                         {"F03.2", "F06.2", "F09.1", "F10.2"})


if __name__ == "__main__":
    unittest.main()
