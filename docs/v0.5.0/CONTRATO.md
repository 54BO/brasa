# Contrato de interpretação · v0.5.x

Desde a v0.5.1, uma compra nova com um único item sem preço e uma única quantidade em kg, g, L ou ml pode ter a unidade abreviada pela IA no trecho. O adaptador exige que a unidade equivalente recupere a sequência da mensagem e que o número coincida. Nesse caso aceita `duvida: valor` e `alvo: 1` redundantes, descarta a base presumida e pede o preço. As verificações financeiras continuam obrigatórias. Não se aplica a edições nem a lotes.

Fonte do JSON Schema: [`schema()` e `validar()`](../../src/ia.rs). [Uma resposta completa por intenção](exemplos.json) e [instruções](../../src/instrucao.txt). O HTTP usa `json_schema` estrito, nome `compras`, `openai/gpt-oss-120b`, `temperature=0`, `reasoning_effort=low`, 12 segundos, sem redirecionamento nem repetição do cliente em produção. Não há segundo pedido para redação ou reparo.

Todas as chaves são obrigatórias. Objetos são fechados. `?` abaixo indica **valor** anulável. Listas vazias representam ausência de compras/itens. O Rust limita o conjunto final a 12 itens, quantidades positivas até 100.000 com até 3 casas e valores de 1 a 1.000.000.000 centavos. Campos de texto passam ainda pelos limites do adaptador e do domínio.

| Objeto | Campos |
|---|---|
| Raiz | `acao`: nova, completar, corrigir, consultar, esclarecer ou outra; `duvida`: alvo, valor, incerteza, negacao, intencao ou null; `consulta`: objeto; `compras`: lista de compras; `total_conjunto`: inteiro?; `evidencia_total`: texto? |
| Consulta | `escopo`: total, loja, produto, linha ou null; `local`, `produto`: texto?; `linha`: inteiro? |
| Compra | `alvo`: inteiro?; `local`: texto?; `data`: AAAA-MM-DD?; `total_informado`: inteiro?; `evidencia_total`: texto?; `itens`: lista de itens |
| Item | `linha`: inteiro?; `produto`, `unidade`, `unidade_conteudo`, `cotacao`, `destino`, `evidencia_subtotal`: texto?; `quantidade`, `anterior`, `conteudo`: número?; `preco`, `subtotal`: inteiro?; `base`: item, unidade, medida, incerta ou null; `operacao`: editar, adicionar, remover, trocar, mover ou null; `trecho`: texto literal de até 600 caracteres |

- `nova`: fatos independentes. Referências e operação nulas. `completar` responde ao rascunho; `corrigir` atua no último grupo ativo. Numeração de alvo inicia em 1. Linha usa a referência enviada, inclusive se houver lacunas. Nulo preserva campo em edição. Adição não tem linha. `mover` informa destino, `trocar` o novo produto. Cada total declarado exige evidência própria. O adaptador separa `subtotal` da cotação e descarta a evidência após a conferência. `anterior` é conferido contra o item original quando informado.
- `consultar`: somente o filtro correspondente ao escopo; `compras=[]`. Fora de consulta todos os campos de `consulta` são nulos. `outra`: sem efeito. `esclarecer`: motivo estruturado; se a mesma mercadoria aparecer em lojas diferentes, pode trazer a quantidade proposta sem operação nem alvo para **perguntar** qual loja. Não pode confirmar mudança. `pergunta` livre é incompatível com o esquema novo.
- Exemplos inválidos: incluir `conta`, `calculo` ou `sucesso`, omitir `cotacao` mesmo quando nula, passar `preco:"12"`, `quantidade:0.0001`, operação `apagar`, misturar consulta com compra ou editar sem linha. O executor histórico pode injetar estruturas internas parciais. O caminho HTTP sempre aplica o esquema completo.

## Decisão e estado

1. Telegram filtra chat e remetente. `receber` procura conta + mensagem antes da interpretação. Comandos e respostas locais completas usam zero chamadas. Tentativas locais operam numa cópia. Texto livre passa uma vez ao `FnOnce`, incluindo a mensagem completa, data UTC−03 e `contexto` nulo, `ultima` ou `rascunho` com pergunta, campo e referências. Mantêm-se todos os candidatos, sem enviar catálogo, chaves SQL, assinatura, cálculo, identificadores de perfil ou transcrição.
2. Compara-se texto em minúsculas sem acentos e espaços repetidos. Tokens preservam sinais negativos, `/` e separadores decimais. O caminho HTTP exige trecho localizado. As compatibilidades do domínio para anotações separadas por vírgulas e omissão de preposição nas fixtures antigas não dispensam essa verificação. Um número pode ser quantidade, conteúdo, cotação ou subtotal: o cálculo usa inteiros e arredonda a linha uma vez.
3. Registro incompleto mantém fatos no rascunho. A compra ativa fica intacta até resolver preço, divergência, grafia e loja. `👍` só para grafia. Alteração sensível mostra prévia; uma ressalva pode gerar outra prévia, exige novo texto afirmativo. A confirmação verifica versões dos registros. Ao mover o último item para uma loja já existente, a origem é marcada desfeita na mesma transação. `/ultima` e consultas não consomem resposta. Cancelamento limpa as pendências da conta.
4. Persiste-se aprendizado, compras, origens e resposta na mesma transação. A conexão continua sequencial, com transação diferida e sem escrita durante o pedido. Reentrega recupera o texto confirmado. A versão SQLite e o envelope do rascunho continuam em 4. Os campos adicionais são opcionais. Um binário anterior pode recusar pendências novas; use backup compatível.

| Regra revisada | Risco e proteção | Testes |
|---|---|---|
| Qualquer “mais” somava | Operação e acréscimo compatíveis por linha; contradição pede decisão | FIN01–03, FIN17, C14 |
| Preço único e limpeza de cotação | Cotação anterior/posterior, subtotal separado, conteúdo conferido | FIN04–12, F01–07 anteriores |
| Escolha da loja/posição | Conferir loja, produto, variante e linha; validar remoções contra posições originais | FIN13–14, D01, CON08b |
| Bloqueio global de pergunta | Registro com pedido explícito e compra passada; consulta limitada ao grupo ativo | H, I05, CON02b |
| Repetição de confirmação | Respostas compostas, prévia renovada e retomada com exemplos | I02–04, CON06 |
| Data única imposta a todas as lojas | Datas separadas e limites pelo envio | CON15, `fronteiras_de_data` |
| Pergunta escrita pelo modelo | Motivo fechado e texto local | CON14, K, `falhas_http` |
