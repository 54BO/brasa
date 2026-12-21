# Brasa v0.3.1 — testes de digitação e registro

18/12/2026 · commit `32c15d2` · testes em bancos SQLite descartáveis. Sem alterações nas compras do cliente. Todos os preços e locais dos testes são fictícios. A data de referência para “ontem” é 18/12/2026.

## Como interpretar os resultados

Foram usados dois caminhos. O primeiro envia uma conversa à Groq, processa a resposta com o Brasa e confere o SQLite. O segundo fornece a saída estruturada diretamente ao Rust, simulando o que acontece quando a IA preserva uma grafia ruim. Este último é repetível e testa as regras de cadastro, sem medir a taxa de erros da IA. Não foram enviados testes pelo Telegram.

## Conversas com a Groq — 24 mensagens e 7 retestes

Testes em 22 conversas independentes na primeira rodada, com três mensagens em sequência na mesma conversa (16–18). Cada reteste começou sem histórico. Tempo médio na primeira rodada: 1,50 s, entre 0,84 e 2,03 s, sem transporte do Telegram nem espera entre casos para respeitar a cota gratuita. Não há uma taxa de acerto estimada para uso real.

| Nº | Entrada (algumas abreviadas) | Observação |
|---|---|---|
| 1 | `COMPREI    2,5 KG   DE   CONTRA FILÉ   NO   MERCADO   BOM   A 39,90 O KG!!!` | R$ 99,75, família correta. Exibiu “Mercado BOM”. |
| 2 | `comprei 2,5kg de contra-file,no mercado bom...39,90/kg` | R$ 99,75, contra-filé. |
| 3 | `cOmPrEi  2 , 5 kg de conTra   fiLe no mercado bom a R$ 39 , 90 o kg` | R$ 99,75, contra-filé. |
| 4 | `mercado bom,2.5kg,contra,39.90/kg` | R$ 99,75, contra-filé. |
| 5 | `comprei2kg de picanha no zaffari por150reais` | R$ 150, R$ 75/kg. |
| 6 | `bah   ontemmm pegeui 1kg e meio de vaziu no   nacinal,,, 90 pila tudo` | Entendeu ontem, 1,5 kg de vazio e R$ 90. Manteve “Nacinal”, sem histórico para comparar. |
| 7 | `No Atacadao: 2kg de picanha R$80/kg;` e na linha seguinte `3kg de linguica toscana R$ 21,50/kg. total: R$224,50` | Perguntou se “lingica toscana” era “linguiça toscana”. O texto enviado continha “linguica”. Ficou pendente. |
| 8 | `no Zaffari peguei 3 pacotes de 500g de pão de alho a 12,90 cada` | Gravou R$ 12,90 no total e R$ 4,30/pacote. Esperado: R$ 38,70. Perdeu o peso da embalagem. |
| 9 | `peguei 500g de contra no Mercado Sul a 49,90 o kg` | Converteu para 0,5 kg e R$ 24,95 corretamente. |
| 10 | `paguei 1.234,56 nos 15kg de picanha no mercado do zé` | Pediu novamente o preço. |
| 11 | `comprei 2kg de picanha suina no Sul por 65,00` | R$ 65, família picanha suína. |
| 12 | `2 kg de picanha suinaaa no Sul por 65 tudo` | R$ 65, mas vinculou à família picanha bovina. |
| 13 | `não comprei a picanha de 80/kg no mercado A, só levei 2 kg de vazio por 90 reais lá` | Gravou somente o vazio. |
| 14 | `vi 3kg de costela bovina por 65 no Zaffari mas NAO comprei!!!` | Nada gravado. Resposta genérica de apresentação. |
| 15 | `vou comprar amanhã 4kg de contra por 160 no mercado bom, anota pra eu lembrar` | Explicou que só aceita compras feitas. |
| 16 | `comprei 2kg de contra no mercado sul a 40 o kg` | R$ 80. |
| 17 | `ops... na vdd foram 3,5kg e nao 2!!` | Corrigiu para R$ 140, preservando R$ 40/kg. |
| 18 | `ah e mais 1 kg de contra la tbm, mesmo preco` | Acrescentou uma linha na compra anterior, total R$ 180. A descrição ficou “contra-filé la”. |
| 19 | `comprei 2 kg de alcatra no nacional por 98 e 1 kg de linguiça no zaffari por 25` | Nada gravado. Apresentou-se novamente, sem orientar a separar os mercados. |
| 20 | `comprei 2kg de fraldinha no super bom por 45,9o o quilo` | Entendeu a letra “o” como zero: R$ 91,80. |
| 21 | `no Nacional, 2kg de costela temperada por 70` | Gravou sem família e sem perguntar espécie. |
| 22 | `peguei 2kg de picanha no Zaffari 80` | Assumiu R$ 80 no total, embora pudesse ser por kg. |
| 23 | `meio quilo de coração de galinha a 30 o quilo e um saco de carvão de 5kg por 20 no mercado x` | R$ 35 corretamente. Perdeu os 5 kg do saco de carvão. |
| 24 | `no MERCADO SUL comprei 2 kg de pi canha por 120,00` | R$ 120, produto “pi canha” sem família. |

**Retestes:** em duas repetições idênticas do caso 8 o total saiu correto (R$ 38,70), mas os 500 g continuaram ausentes. Sem mencionar o peso, o preço também saiu correto. `NO ZAFFARI 3 PCT PÃO DE ALHO 500G R$12,90 CADA` acertou o total, gravou “NO Zaffari” e “PCT” e perdeu o peso. O caso 10 foi reconhecido na segunda tentativa e também com `R$` explícito. Repetir o caso 22 voltou a produzir R$ 80 totais sem perguntar a base do preço.

## Comparação com os 508 termos do catálogo

Cada entrada parte de um termo com família conhecida. O teste transforma o texto e compara o ID da família esperada com o cadastro feito pelo bot. O controle usa as chaves de pesquisa, que já estão em minúsculas e sem acentos. Transformações que deixam o texto inalterado são omitidas. A comparação é da **família**, não de todos os detalhes de exibição do nome.

| Alteração simulada | Casos | Família original | Outra família | Sem família | Pediu confirmação |
|---|---:|---:|---:|---:|---:|
| Controle | 508 | 508 | 0 | 0 | 0 |
| Maiúsculas | 508 | 508 | 0 | 0 | 0 |
| Maiúsculas e minúsculas alternadas | 508 | 508 | 0 | 0 | 0 |
| Espaços nas pontas e entre palavras | 508 | 508 | 0 | 0 | 0 |
| Hífens entre palavras | 322 | 322 | 0 | 0 | 0 |
| Sufixo de marca | 508 | 508 | 0 | 0 | 0 |
| Espaço extra no meio do texto | 508 | 178 | 13 | 302 | 15 |
| Retirada de todos os espaços | 322 | 7 | 0 | 315 | 0 |
| Omissão de uma letra ou espaço central | 508 | 19 | 25 | 130 | 334 |
| Inversão de dois caracteres centrais | 508 | 6 | 20 | 17 | 462 |
| Vírgula no final | 508 | 43 | 48 | 4 | 413 |
| Três exclamações no final | 508 | 43 | 48 | 406 | 11 |

Os 5.721 casos incluem transformações artificiais. Não representam a distribuição de mensagens dos clientes. Houve 154 associações com outra família, 33 delas em outra categoria. Uma grafia pode virar um termo válido diferente. Pedir confirmação é desejável quando há risco de mudar o produto. Uma sugestão também pode ser incorreta: `coxao mole!!!` gerou “coxa de frango mole!!!”.

O [CSV de diagnóstico](Brasa-casos-v0.3.1.csv) contém os 2.563 casos em que a família esperada não foi gravada imediatamente. São 1.213 sugestões da família esperada, 22 sugestões de outra família, 1.174 registros sem família e 154 registros em outra família. O CSV inclui, portanto, confirmações desejáveis.

## Problemas reproduzidos diretamente no Rust

1. **Espécie incorreta sem aviso.** `picanha suina,`, `picanha suin` e `picanha suinaaa` entraram na família bovina. A regra encontra o prefixo `picanha` e trata a parte que falhou como complemento livre. `coxa omole` entrou como coxa de frango.
2. **Pergunta sobre a espécie ignorada.** `costela` pediu esclarecimento, mas `costela temperada`, `coração temperado` e `chuleta temperada` foram registrados sem família.
3. **Ordem e separação das palavras.** `picanha Friboi` foi classificada; `Friboi picanha` e `ANGUS picanha` ficaram sem família. `pi canha` e `mamin ha` também. `contra flié` produziu “contra-filé flié”.
4. **Confirmação trava a conversa.** `SIM!!` e `isso mesmo!` funcionaram; `sim,`, `Sim 👍`, `sim, isso`, `simm`, `não, quis dizer maminha` e `sim, mas foram 3kg` repetiram a pergunta. `é esse` funcionou para local, mas não para produto. `cancelar.` e `cancelar!` foram encaminhados para a IA; `cancelar` funcionou localmente.
5. **Estabelecimento duplicado.** Com “Mercado Bom” cadastrado, `Mercado Bom!!!` e `Mercado Bom 🥩` entraram como novos locais. `Mercado Bom.` pediu confirmação. Maiúsculas e vários espaços entre palavras funcionaram.
6. **Reuso de apelidos.** Depois de aceitar `contraa` como “contra-filé”, o texto `contraa filé` virou “contra-filé filé”. Depois de confirmar `picnha`, a grafia `picnha suína` gerou a sugestão correta, mas `picnha suína!!!` foi vinculada à família bovina.

## Valores e persistência

- 16 testes existentes passaram. A suíte padrão deixa de fora o teste de rede; as conversas reais foram feitas separadamente.
- 14.784 combinações de quantidade, medida, preço e base. 14.553 registros com totais positivos conferidos na resposta, na tabela de compras e na consulta de itens. Outros 231 casos resultariam em subtotal arredondado de zero centavos e não foram confirmados.
- 1.800 reentregas em 120 contas simuladas, incluindo correção e desfazer. As respostas permaneceram iguais e não houve lançamento duplicado por reentrega do mesmo ID. Repetir um texto com outro ID é outro cenário.
- Fechar e reabrir o banco entre uma pergunta e a confirmação preservou rascunhos, locais e apelidos. Uma segunda conta ainda precisou confirmar a mesma grafia, como esperado.
- Ao alterar de 3 para 4 kg, o bot recalculou R$ 30 para R$ 40 quando o preço era R$ 10/kg. Manteve R$ 30 quando esse era o total informado. Uma compra com itens somando R$ 134 e total declarado de R$ 135 ficou pendente até a correção.

## Testes de falha simulada entre IA e Rust

Estas falhas foram induzidas entregando dados incorretos ao processamento local. Mostram o que pode ocorrer se o modelo se enganar.

| Situação simulada | Resultado observado | Proteção recomendada |
|---|---|---|
| Compra registrada com fraldinha e maminha a R$ 67 cada. Ao corrigir a quantidade de fraldinha, o modelo devolve apenas a fraldinha. | O bot respondeu “Corrigi” e a maminha sumiu. R$ 134 viraram R$ 67. Para um rascunho, essa mesma omissão foi bloqueada. | Comparar a compra anterior e a nova. Exigir confirmação para remover ou substituir itens sem instrução explícita. |
| Para 500 g a R$ 49,90/kg, o modelo envia 500 como quantidade e preço por unidade em gramas, sem converter. | Seriam registrados R$ 24.950,00 em vez de R$ 24,95. | Separar unidade da quantidade e unidade da cotação no contrato com a IA. Converter no Rust e conferir valores atípicos antes de salvar. |
| O próprio usuário envia o mesmo texto duas vezes, com IDs diferentes e as duas extrações indicam compra nova. | Duas compras ativas. | Para mensagens iguais em intervalo curto, perguntar se é outra compra. Não descartar automaticamente. |

## Ordem de correção recomendada

1. Impedir perda de itens e valores incoerentes, inclusive nas correções.
2. Resolver espécie e nome completo antes de aceitar o primeiro trecho de uma descrição. Tratar pontuação periférica sem remover sinais de valores monetários e quantidades.
3. Aceitar respostas curtas com pontuação, emojis e complementos. Ao receber “sim, mas foram 3 kg”, confirmar a grafia e reaplicar a correção à compra ainda pendente.
4. Reconhecer nomes compostos com espaços faltando e produtos com marca antes do corte. Tratar locais com abreviações e emojis sem fundir filiais numeradas.
