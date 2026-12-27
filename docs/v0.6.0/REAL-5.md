# Etapa 5 · resultados reais da Groq Free

A = v0.4.0; B = candidata 2. Tempos em ms. Traços por turno em [rodada-5](rodada-5/). Pendente indica ausência de observação. Uma recusa conta como falha mesmo sem alteração. A tabela segue a ordem prevista para os pares. [Análise e recomendação](RESULTADOS-5.md).

Em F02.1-B, `centavos` é a primeira asserção de resultado que falhou: 0 ativos em vez de 9.000. A primeira divergência na interpretação foi a ausência da loja Sul (`local: null`). O preço de 4.500/kg e o subtotal de 9.000 ficaram no rascunho. Pergunta evitável. A rodada parou antes de F02.1-A.

Tentativas: **3/48**. Sem retorno registrado: nenhuma.

| Versão | Turnos corretos | Chamadas | Entrada | Saída | Total | Mediana IA | Sinais de pergunta |
|---|---|---|---|---|---|---|---|
| A | 1/1 | 1 | 1012 | 314 | 1326 | 984.0 | 0 |
| B | 1/2 | 2 | 2026 | 774 | 2800 | 1044.0 | 1 |

| Fluxo | A | B |
|---|---|---|
| F01 | Correto | Correto |
| F02 | Pendente | F02.1: centavos |
| F03 | Pendente | Pendente |
| F06 | Pendente | Pendente |
| F04 | Pendente | Pendente |
| F05 | Pendente | Pendente |
| F07 | Pendente | Pendente |
| F10 | Pendente | Pendente |
| F11 | Pendente | Pendente |
| F08 | Pendente | Pendente |
| F12 | Pendente | Pendente |
| F09 | Pendente | Pendente |

## F01

| Turno | Mensagem | Esperado (cent.) | Observado (cent.) | Resposta | Tokens E/S/total | IA / turno | Diferenças |
|---|---|---|---|---|---|---|---|
| [F01.1-A](rodada-5/F01.1-A.json) | No Sul, 2 kg de picanha por 150 | 15000  | 15000 sem pendência | Anotei ✅ / Sul · 21/12/2026 / 2 kg de picanha · R$ 150,00 (R$ 75,00/kg) | 1012/314/1326 | 984.0 / 1013.3 | OK |
| [F01.1-B](rodada-5/F01.1-B.json) | No Sul, 2 kg de picanha por 150 | 15000  | 15000 sem pendência | Anotei ✅ / Sul · 21/12/2026 / 2 kg de picanha · R$ 150,00 (R$ 75,00/kg) | 1012/323/1335 | 847.8 / 855.2 | OK |

- F01.1-A · 2026-12-26T22:52:44+00:00 · HTTP 200 · interpretação final: `{  "acao": "nova",  "compras": [    {      "alvo": null,      "data": null,      "evidencia_total": null,      "itens": [        {          "base": "item",          "conteudo": null,          "cotacao": null,          "linha": null,          "operacao": null,          "preco": 15000,          "produto": "picanha",          "quantidade": 2,          "trecho": "2 kg de picanha por 150",          "unidade": "kg",          "unidade_conteudo": null        }      ],      "local": "Sul",      "total_informado": null    }  ],  "evidencia_total": null,  "pergunta": null,  "total_conjunto": null}`
- F01.1-B · 2026-12-26T22:53:46+00:00 · HTTP 200 · interpretação final: `{  "acao": "nova",  "compras": [    {      "alvo": 1,      "data": null,      "evidencia_total": null,      "itens": [        {          "base": "item",          "conteudo": null,          "cotacao": null,          "linha": null,          "operacao": null,          "preco": 15000,          "produto": "picanha",          "quantidade": 2,          "trecho": "2 kg de picanha por 150",          "unidade": "kg",          "unidade_conteudo": null        }      ],      "local": "Sul",      "total_informado": null    }  ],  "evidencia_total": null,  "pergunta": null,  "total_conjunto": null}`

## F02

| Turno | Mensagem | Esperado (cent.) | Observado (cent.) | Resposta | Tokens E/S/total | IA / turno | Diferenças |
|---|---|---|---|---|---|---|---|
| [F02.1-B](rodada-5/F02.1-B.json) | Peguei 2kg de vazio no Sul a 45 o quilo | 9000  | 0 Loja | Me diz onde comprou? | 1014/451/1465 | 1240.3 / 1243.2 | centavos, pergunta, linhas, quantidade, compras, resumo, sem confirmação, rascunhos, detalhes, totais por loja |

- F02.1-B · 2026-12-27T14:51:37+00:00 · HTTP 200 · interpretação final: `{  "acao": "nova",  "compras": [    {      "alvo": 1,      "data": null,      "evidencia_total": null,      "itens": [        {          "base": "item",          "conteudo": null,          "cotacao": null,          "linha": null,          "operacao": null,          "preco": 9000,          "produto": "vazio",          "quantidade": 2,          "trecho": "2kg de vazio no Sul a 45 o quilo",          "unidade": "kg",          "unidade_conteudo": null        }      ],      "local": null,      "total_informado": null    }  ],  "evidencia_total": null,  "pergunta": null,  "total_conjunto": null}`
