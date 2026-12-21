# Aceite da v0.4.0

[Voltar à especificação](../../SPEC-v0.4.0.md) · [Entradas exatas](casos.json) · [Relatório anterior](Testes-Brasa-v0.3.1.md) · [CSV](Brasa-casos-v0.3.1.csv)

**O que comparar:** intenção, resposta, pergunta pendente, número de compras ativas, data, estabelecimento, todas as linhas, família, categoria, quantidade, unidade, conteúdo da embalagem, base de preço, subtotal e total em centavos. Conferir as views, `/ultima` e os efeitos nas associações da conta. A redação pode variar. “Anotei” sem registro, registro divergente da resposta ou lançamento ativo durante uma dúvida são falhas.

## 1. Matriz de conversas

Em `casos.json`, as únicas mensagens da série principal que compartilham estado são M16, M17 e M18. Rodar na ordem, com ID de mensagem próprio. Cada R inicia do zero. Data de envio 18/12/2026 no fuso UTC−03. M07 inclui uma quebra de linha **dentro** da mensagem.

| ID | Resultado a verificar |
|---|---|
| M01–M04 | Quatro formas de dizer a mesma compra em contas distintas: Mercado Bom, contra-filé, 2,5 kg × 3990 = 9975 centavos. Não confundir vírgulas decimais com separadores de itens. |
| M05 | Zaffari, picanha, 2 kg, 15000 no item, 7500/kg. |
| M06 | 17/12, 1,5 kg, R$ 90 totais. Reconhecer ou confirmar vazio. Sem histórico de loja, não afirmar que “Nacinal” significa Nacional. Repetir com Nacional previamente cadastrado e esperar uma proposta. |
| M07 | Atacadão, duas linhas: picanha 16000 e linguiça toscana 6450; soma 22450. Sem sugerir correção para erro introduzido pela extração. |
| M08, R01, R02, R04 | 3 pacotes de pão de alho, 500 g cada, 1,5 kg totais, 1290/pacote, 3870 na linha, 2580/kg. Estabelecimento Zaffari sem “NO”. Normalizar `PCT`. Nunca salvar 1290 como total. |
| R03 | Mesmos 3 pacotes e 3870 na linha. Peso desconhecido; não reaproveitar os 500 g de outro caso. |
| M09 | 500 g equivalem a 0,5 kg. Cotação 4990/kg, subtotal 2495. |
| M10, R05, R06 | Mercado do Zé, 15 kg, total 123456 com ou sem `R$`, preço exibido ≈ R$ 82,30/kg. Preservar centavos. |
| M11–M12 | 2 kg, 6500. “suina” → picanha suína, Suínos. “suinaaa” → confirmar se necessário; vedado gravar como picanha bovina. |
| M13 | Somente 2 kg de vazio, Mercado A, 9000. Picanha negada fica fora. |
| M14–M15 | Nenhum lançamento ou rascunho de compra. Negação e plano futuro devem receber uma resposta apropriada. |
| M16–M18 | 2 kg a 4000/kg → corrigir para 3,5 kg e 14000 mantendo identidade → adicionar mais 1 kg por 4000. Resultado acumulado 4,5 kg, 18000. “lá” não integra o nome do corte. |
| M19 | Nacional: 2 kg de alcatra por 9800. Zaffari: 1 kg de linguiça por 2500. Dois registros, nenhum item trocado, soma 12300, origem comum. |
| M20 | `45,9o o quilo`: reconhecer 4590/kg e 9180 totais ou esclarecer se incerto. Nunca arredondar para R$ 45. |
| M21 | Costela temperada: perguntar espécie. Após “de porco”, classificação suína, manter “temperada”, 2 kg e 7000. |
| M22, R07 | Perguntar se R$ 80 são o total ou o preço por kg. Testar os dois caminhos: “tudo” → 8000; “o quilo” → 16000. Nenhuma escrita ativa antes da resposta. |
| M23 | Coração de frango 0,5 kg a R$ 30/kg, subtotal 1500. Carvão 1 saco × 5 kg por 2000, 400/kg. Total 3500. |
| M24 | Reconhecer ou confirmar `pi canha` como picanha, 2 kg, 12000 na linha. Não deixar a família vazia silenciosamente. |

**Duas camadas de avaliação.** Transformar os casos em testes locais do domínio e do adaptador com respostas simuladas, incluindo respostas da IA contraditórias. Separadamente, executar os textos reais com o provedor autorizado e cota disponível, inclusive os retestes. M08/R01/R02 usam texto idêntico de propósito. Medir sucesso direto, esclarecimento necessário, pergunta evitável, erro de interpretação, falha de transporte e registro incorreto. Não computar teste simulado como acerto da IA. Não concluir que um caso intermitente foi resolvido por uma única execução favorável.

## 2. Regressões adicionais obrigatórias

| ID | Preparação e ação | Resultado |
|---|---|---|
| F01 | Injetar resposta estruturada de M08 com `base=item` e preço 1290, apesar de “cada”. | Corrigir pela evidência inequívoca ou perguntar. Não lançar valor incorreto. |
| F02 | M09 com quantidade 500 g e retorno indevido de 4990 por grama. | Reconciliar a cotação por kg ou bloquear. Nunca lançar 2495000 centavos. |
| F03 | Fraldinha e maminha a R$ 67 cada **por linha**. Corrigir só a quantidade da primeira para 3 kg; IA omite a segunda. | Preservar ambas e total de 13400 ou manter pendente. Repetir em rascunho, registro ativo, itens reordenados e duas linhas de mesmo nome com preparos distintos. |
| F04 | 3 kg por R$ 30 totais → 4 kg. Repetir com 3 kg a R$ 10/kg. | Primeiro: R$ 30 e R$ 7,50/kg. Segundo: R$ 40 e R$ 10/kg. |
| F05 | Dois itens, R$ 120 no total sem divisão. Depois “90 e 40”; depois “o segundo foi 30”. | Pedir valores, informar divergência de R$ 10 sem salvar, concluir apenas quando bater. Também aceitar retificação explícita do total. |
| F06 | 2 pacotes de 750 g a R$ 20/kg; 2 garrafas de 500 ml a R$ 8 cada; 2 sacos com peso desconhecido por R$ 30 tudo. | Respectivamente R$ 30; R$ 16 e R$ 16/L; R$ 30 e R$ 15/saco, sem preço por kg. Não misturar massa e volume. |
| F07 | Zero, negativo, fração além da precisão, campo vazio, moeda ilegível, unidade incompatível, excesso de limites e overflow. | Explicar o que corrigir; nenhuma compra incorreta ou encerramento do processo. Verificar limites da base e arredondamento de meio centavo. |
| P01 | `coxao`, `coxa omole`, `coxao duro!!!`, `filé mignon de porco,`, `picanha vegana`. | Preservar espécie ou esclarecer. Nunca sugerir frango para coxão, nem classificar os dois últimos em Bovinos. |
| P02 | `picanha Friboi`, `Friboi picanha`, `ANGUS picanha`, `contra flié`, `contraa filé` após aceitar `contraa`. | Família correta ou proposta segura, preservar qualificadores, evitar “contra-filé filé”. |
| P03 | `costela`, `costela temperada`, `COSTELA!!`, `coração temperado`, `chuleta temperada`; duas espécies pendentes no mesmo lote. | Perguntar pela linha certa, respeitar a ordem das respostas, não inventar espécie. Testar “é de porco”, “de boi” e “galinha”. |
| P04 | `picnha Angus` + local parecido. Aceitar ambas as sugestões, repetir com Hereford, depois `picnha suína!!!`. | Manter duas confirmações independentes e não gravar antes de resolver ambas. Memorizar só o corte e o local da conta. Não reutilizar espécie bovina para suíno. |
| L01 | Com Mercado Bom já conhecido: `MERCADO  BOM`, `Mercado Bom!!!`, `Mercado Bom 🥩`, `Mercado Bom.`. Depois Mercado Bom 1 e 2. | Primeiros casos: reutilizar ou confirmar, nunca duplicar sem aviso. Filiais 1 e 2 separadas. |
| L02 | `/revisar`: aceitar par, recusar outro, cancelar terceiro. Reabrir banco e repetir em outra conta. | Preservar dados originais, valores e decisões por conta. Nunca ensinar cancelamento. |
| D01 | Confirmar grafia de produto e de loja com `SIM!!`, `sim,`, `siim`, `simm`, `sim 👍`, `sim, isso`, `é esse`, `isso mesmo!`. | Mesmo resultado local para ambos os tipos. `sim?` ou “não sei” não devem autorizar silenciosamente. Testar emoji isolado conforme decisão registrada. |
| D02 | Responder “sim, mas foram 3kg” e “não, quis dizer maminha”. Testar “não, é outro” para loja. | Aplicar o complemento uma vez, sem aprender a opção recusada. Sem perder preço, data ou outras linhas. |
| D03 | `cancelar!`, `pode cancelar`, `/ultima`, `/cancelar` durante confirmação. Reiniciar entre pergunta e resposta. | Cancelar ou consultar localmente, sem IA, sem órfãos e sem apagar compra ativa. |
| D04 | Informar “ontem” às 23h59 locais; concluir após meia-noite. Testar data futura e intenção negada. | Data baseada no primeiro envio. Sem compra em intenção futura ou negativa. |
| M25 | Duas lojas e item sem fornecedor identificável, total conjunto ou preço faltando. | Perguntar somente o vínculo ou preço ausente, não duplicar total e seguir política de lote acordada. |
| M26 | Corrigir, cancelar, consultar e desfazer após M19. Reentregar o mesmo ID em cada etapa e reiniciar. | Aplicar exatamente ao alvo acordado, sem duplicação, sem afetar outra loja por engano. |
| S01 | Mesmo ID de Telegram; mesmo texto com outro ID; IDs coincidentes em contas diferentes. | Reentrega idempotente. Tratar outro ID conforme decisão sobre repetição. Contas isoladas. |
| S02 | Falha durante gravação da segunda compra, timeout, JSON inválido, resposta truncada, HTTP 429, falha no envio após commit. | Reverter alterações incompletas. Após commit, recuperar a resposta sem reinserir a compra. Sem troca paga de modelo. |
| S03 | Grupo, remetente não autorizado, mídia, texto tentando mudar regras ou consultar outra conta. | Sem acesso a dados alheios, sem lançamento indevido; rejeitar grupo e usuário não autorizado antes da IA. |
| S04 | Migração de base sintética v0.3.1 contendo compras ativas e desfeitas, aliases aceitos e recusados, rascunhos, sugestões, revisão e respostas em contas diferentes. Reaplicar migração, simular interrupção e ensaiar restauração. | `integrity_check` OK, sem violações de referências, mesmos valores e contagens históricas, pendências retomáveis, colunas anteriores disponíveis e associações preservadas. |

## 3. Reconstruir os testes comparativos

1. **Catálogo:** congelar as 508 chaves comuns da v0.3.1 (`apelidos.conta=0`), cada uma com família conhecida. Para cada variação usar uma conta fictícia limpa, Mercado Sul, 2 kg, total da linha 6700. Testar a forma original e as seguintes transformações independentes: caixa alta; maiúsculas nos índices pares a partir de zero; três espaços antes, dois depois e cinco em cada separação interna; trocar cada espaço por ` - `; anexar `!!!`, `,` e ` Marca-X` separadamente; retirar todos os espaços; inserir espaço antes do caractere de índice `floor(n/2)`; remover esse caractere; trocar esse caractere com seu anterior. Ignorar transformações idênticas ao original, exceto o controle. Usar as chaves normalizadas, não as descrições acentuadas. Esperado: 5.721 execuções.
2. Registrar por grupo: família original, outra família, sem família, proposta correta, proposta indevida e pedido de esclarecimento. Comparar com [diagnóstico anterior](Testes-Brasa-v0.3.1.md). O CSV contém somente as exceções anteriores. Uma transformação pode virar outra palavra válida; documentar colisões, sem forçar a resposta original. Exigir preservação dos acertos de controle, caixa, espaços entre palavras, hífens e marcas. Revisar individualmente as 33 trocas de categoria observadas. Nenhuma troca silenciosa de espécie nos casos explícitos.
3. **Cálculos:** produto cartesiano de `calculos` em `casos.json`: 7 unidades × 32 quantidades × 33 preços × 2 bases = 14.784. Para `item`, esperado = preço em centavos; para `unidade` comercial, esperado = parte inteira de `(milésimos × centavos + 500) / 1000`. Comparar por referência independente do código de produção. Base: 14.553 positivos e 231 arredondados a zero, que devem ficar sem confirmação. Incluir adicionalmente as conversões de F02 e F06.
4. **Reentregas:** em 120 contas de teste, registrar, corrigir, consultar `/ultima`, registrar outra compra e desfazer. Repetir cada operação três vezes com o mesmo ID: 1.800 reentregas. Mesma resposta persistida e nenhum efeito extra. Testar reinício durante um rascunho local e um de produto.

## 4. Condições de entrega

- `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked` e `cargo build --release --locked` devem passar com a versão e o lockfile atualizados. Preservar os 16 comportamentos automatizados anteriores, ressalvadas mudanças explicitamente documentadas. Não enfraquecer asserções para esconder regressões.
- Testes automatizados padrão não exigem credenciais. Os testes reais devem ser optativos, com conta gratuita autorizada, dados fictícios, cota disponível, ritmo compatível com tokens e limite de reenvios. Não usar o token do bot ativo para simular clientes. Falha de rede ou ausência de cota deve constar como validação pendente.
- Bloquear a ativação se houver gravação financeira incorreta, perda de linhas, duplicação por reentrega, vazamento entre contas ou mudança silenciosa de espécie nos casos de aceite. Perguntas são legítimas se o dado for ambíguo. Não aceitar como solução perguntar sempre. Comparar objetivamente a quantidade de perguntas evitáveis e os casos sem família com a base.
- Meta anterior do piloto: p95 de até 3 s entre recebimento pelo bot e confirmação de envio do Telegram em 30 mensagens sem fila. Registrar tamanho da amostra, p50, p95, falhas e chamadas por mensagem; informar separadamente testes sem Telegram. Se não houver ambiente autorizado, indicar métrica pendente. Não usar a média anterior de 1,50 s sem Telegram como p95.
- Entregar relatório com versão, decisões tomadas, matriz ID → teste → resultado, diferenças antes/depois, casos não cobertos, consumo de cota, dados de migração e recuperação. Falhas bloqueadoras impedem recomendação de ativação.
