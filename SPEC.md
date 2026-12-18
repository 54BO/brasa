# Brasa — especificação portátil do marco 1

Desenvolva em Rust um bot privado de Telegram para um churrasqueiro brasileiro registrar compras por mensagem de texto, como se falasse com um gestor. Priorize baixa latência e uso sem treinamento. Entregue código, esquema SQLite, instruções de execução, exemplo de configuração sem segredos, testes locais e avaliação opcional com IA real. Exclua áudio, OCR, WhatsApp, dashboard e autenticação web deste marco.

## Experiência acordada

1. Aceitar somente contas Telegram autorizadas por ID numérico em chat privado. Isolar compras e conversa por conta. Ignorar outros remetentes antes de consultar IA. Para mídia, orientar o uso de texto.
2. Interpretar português brasileiro livre com Groq Free, `openai/gpt-oss-120b`, JSON Schema estrito. Aceitar fala coloquial, abreviações, erros comuns, medidas fracionárias, números por extenso, ordem livre e múltiplos itens. Não exigir formulário, comando ou catálogo. Distinguir compra realizada de intenção futura, orçamento, pergunta, negação, venda ou consumo.
3. Exigir estabelecimento e, para **cada** item, produto, quantidade positiva, unidade e preço. Aceitar preço por unidade de medida ou total da linha. Perguntar quando a base estiver ambígua. Nunca estimar preços, dividir o total ou deduzir por diferença. Se houver total geral explícito para vários itens, conferir a soma. Uma divergência mantém o rascunho.
4. Guardar dados parciais, pedir apenas o que falta e aceitar respostas curtas contextualizadas. Resolver datas relativas em relação ao envio; usar a data da mensagem quando omitida. Sem confirmação adicional, salvar uma compra completa e devolver local, data, itens, quantidades, preços e total. Não indicar sucesso antes de persistir.
5. Aceitar correção da última compra ativa sem duplicar o lançamento. Correção incompleta mantém a compra original até ser resolvida. `cancelar` descarta apenas o rascunho. `desfazer` marca a última compra como desfeita, excluindo-a dos relatórios. Se houver rascunho, pedir cancelamento antes de desfazer. `/ultima` consulta o último registro ativo.

## Revisão 0.2.0 — identidade de locais e preços

- Cadastro por conta. Normalizar caixa, espaços e diacríticos para comparação. Exibir iniciais maiúsculas, preposições minúsculas e acentos em português, preservando nomes próprios. Não inferir que filiais numeradas diferentes são a mesma.
- Para uma grafia nova próxima à conhecida, conservar a compra completa como rascunho e solicitar confirmação. Usar distância de Damerau-Levenshtein de até uma edição a partir de quatro caracteres, duas a partir de doze. Nunca unir por distância sem confirmação. Lembrar tanto a aceitação quanto a recusa. `cancelar` não ensina a variante.
- Para histórico pré-existente, `/revisar` permite agrupar ou distinguir um par por vez. Preservar dados e valores originais, refletir agrupamentos nas consultas. Não enviar lista de locais para a IA.
- Resumo e `/ultima` sempre mostram preço por unidade. Para totais de linha, derivar o custo unitário sem substituir o total. Ex.: 2 kg por R$ 67 → R$ 33,50/kg. Sinalizar com `≈` o arredondamento ao centavo. Apresentar g em R$/kg e ml em R$/L.

## Revisão 0.3.0 — catálogo e vocabulário regional

- Separar famílias, categorias e apelidos do código de conversa. Usar SQLite com catálogo comum e preferências específicas por conta. Identificar família por ID; manter a descrição com marca, raça ou preparo e a unidade de compra. Classificar linhas antigas sem editar o JSON original.
- Normalizar acentos, caixa, espaços e hífens para busca. Priorizar o termo mais específico no início da descrição. `contra` e `contra filé` → `contra-filé`; `picanha Angus` → família `picanha`, preservando Angus; `picanha suína` → família própria. Preservar vazio, fraldinha, entrecot e chuleta como cortes distintos.
- Pedir espécie para termos genéricos como costela e coração. Não memorizar uma espécie padrão. Em compra com vários itens, resolver uma dúvida de cada vez antes de salvar. Para possível erro com uma única família candidata, pedir confirmação e lembrar a decisão nessa conta. Aceitar produtos desconhecidos.
- Desde 0.3.1, ao detectar um erro no início de uma descrição, propor o nome completo com raça, marca ou preparo. Após confirmação de `picnha angus` → `picanha Angus`, memorizar apenas `picnha` → `picanha`. Não aplicar essa família bovina a `picnha suína`. Em caso de dúvida também sobre o estabelecimento, aguardar ambas as confirmações antes de registrar.
- Consultas: `itens_comprados` expõe `produto`, `familia_id`, `familia` e `categoria`. Agregar quantidades apenas em unidades compatíveis.
- **Página futura (fora do marco):** pesquisar por nome, categoria ou apelido; criar família, acrescentar e remover variantes por conta; revisar itens sem família e decisões aprendidas. Exibir conflitos e prévia de compras afetadas antes de reclassificar histórico. Exigir autenticação, permissão por conta, registro de alterações e opção de desfazer.

## Contrato técnico

- Separar adaptador Telegram, extração, regras e persistência. Telegram via HTTPS `getUpdates` com long polling; indicar “digitando” em paralelo com a inferência. Uma instância por bot. Salvar resposta e mudança de estado na mesma transação. Chave de idempotência `(conta, message_id)`: reentrega pode repetir resposta, nunca o lançamento.
- Entrada da IA: data, texto e no máximo rascunho + pergunta anterior ou última compra da própria conta. Tratar texto como dados não confiáveis. A IA não recebe acesso ao banco, ferramentas, credenciais ou IDs. Ações: `nova`, `completar`, `corrigir`, `cancelar`, `desfazer`, `outra`. Retornar pergunta opcional e fotografia completa da compra atualizada ou nulo.
- Compra: `local`, `data` ISO, `total_informado` opcional em centavos e `itens[]`. Item: `produto`, `quantidade`, `unidade`, `preco` em centavos BRL, `base` = `unidade`, `item` ou `incerta`. Campo ausente é nulo. Validar em Rust. Para preço unitário, multiplicar centavos por milésimos de quantidade e arredondar ao centavo mais próximo, metade para cima, por linha. Somar inteiros.
- SQLite: compras, rascunhos e respostas persistentes; disponibilizar consulta por item com conta, compra, data, local, produto, unidade, quantidade, base, preço e subtotal. Só compras ativas nessa consulta. Proteger arquivos e não imprimir conteúdo ou tokens nos logs.
- Configuração local: `TELEGRAM_BOT_TOKEN`, `TELEGRAM_ALLOWED_IDS`, `GROQ_API_KEY`. Sem fallback pago. Falha HTTP, cota, tempo esgotado ou resposta inválida: avisar sem alterar compras ou rascunhos. Comandos locais devem funcionar sem inferência.
- Decisões provisórias do piloto: UTC−03:00, um estabelecimento e uma data por compra, até 12 itens, quantidades com até três decimais, um rascunho por conta, processamento sequencial. Pedir mensagens separadas para locais diferentes. Sem expiração de rascunho. Antes de ampliar o uso, rever retenção, concorrência, limites e fuso com o cliente.

## Cenários de aceite

| Entrada ou sequência | Resultado esperado |
|---|---|
| “comprei 3 kilos de contra filé no mercado x” → “39,90 o quilo” | Perguntar preço e depois salvar 3 kg de contra-filé no Mercado X por R$ 119,70. |
| “opa, eram dois quilos” logo depois | Corrigir para R$ 79,80 na mesma compra. |
| “3k, contra-filé, Atacadão” | Perguntar preço, sem supor valor anterior. |
| “peguei dois quilos de picanha” | Perguntar onde e quanto pagou. |
| “Assaí, 2 kg de alcatra e um saco de carvão, 120 no total” → “90 a carne e 30 o carvão” | Pedir preços individuais; salvar duas linhas, soma R$ 120. Se responder 90 e 40, pedir esclarecimento. |
| “ontem lá no Zé peguei meio quilo de linguiça, quinze conto tudo” | Data de ontem, 0,5 kg, R$ 15 no item. |
| “amanhã vou comprar 5 kg de picanha a 90 no Extra” | Nenhum lançamento. |
| Reentrega, conta não autorizada, falha de IA, quantidade negativa | Nenhum lançamento adicional. |

Rodar testes determinísticos com HTTP simulado e SQLite temporário. Separadamente avaliar frases reais autorizadas, conferir cada campo e medir tempos de ida e volta. Meta inicial proposta para o piloto: p95 de até 3 s do recebimento pelo bot à confirmação de envio pelo Telegram em 30 mensagens sem fila, respeitando a cota. Registrar também o tempo percebido no aparelho. Não declarar precisão nem latência reais com base nas simulações.
