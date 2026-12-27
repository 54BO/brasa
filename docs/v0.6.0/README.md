# Brasa v0.6.0-rc.2 · segunda candidata

**27/12/2026 · Disponível para testes com mensagens fictícias e banco separado.** A candidata melhora a conferência financeira e a continuidade da conversa. Ainda há casos em que o bot confirma uma compra que a pessoa pediu para ignorar. Use o [guia de isolamento e retorno](../../OPERACAO.md#isolamento-e-retorno) antes de testar.

[Resultados completos](RESULTADOS-5.md) · [Respostas reais da Groq](REAL-5.md) · [Histórico](../../CHANGELOG.md)

## O que muda para quem usa

| Situação | Comportamento esperado e verificado localmente |
|---|---|
| “No Nacional 2 kg de picanha, preço por kg 80 reais” | R$ 160,00. A v0.4.0 registrava R$ 80,00 no teste F09. |
| “Comprei 7 quilos de costela hoje no Mercado Sul” → “foi 35 reais o quilo, de boi” | Preserva loja e quantidade, identifica costela bovina e calcula R$ 245,00 em F03. |
| “No Sul 2 kg de picanha” → “foi 89” → “o quilo” | Pergunta a base uma vez e conclui R$ 178,00 em F05. |
| “foi 89 o quilo, mas eram 3 e meio” | Integra preço e nova quantidade: 3,5 kg, R$ 311,50 em F06. |
| Com 2 kg a R$ 80/kg, “corrige, eram 3 kg, não mais 2” | Corrige para uma linha de R$ 240,00 em F10. |
| Na mesma situação inicial, “peguei mais 3 kg de picanha pelo mesmo preço” | Preserva a linha anterior, acrescenta outra e totaliza 5 kg e R$ 400,00 em F11. |
| Vários estabelecimentos | Mostra o total geral e confere cada loja. Se os valores não fecharem, pede esclarecimento antes de gravar. |
| O usuário não consegue responder | Preserva o rascunho. Na segunda dificuldade sem progresso oferece exemplos e `/cancelar`. `/ultima` consulta o último conjunto salvo. |

As interpretações dos exemplos acima foram controladas nos testes locais. Na validação externa, o modelo escolhe o que extrair. A mesma mensagem pode produzir campos diferentes, inclusive com temperatura zero.

## Alterações técnicas

- **Cálculo e validação:** [compra](../../src/compra.rs) e [evidências por lote](../../src/evidencia/lote.rs) verificam quantidade, unidade, cotação, produto e loja. O código trabalha com centavos e milésimos, arredonda uma vez por subtotal e confere os totais declarados sem ratear a diferença.
- **Leitura:** a [normalização](../../src/evidencia/normalizacao.rs) confere abreviações e decimais com a mensagem. Em g e ml, `1.500 g` representa 1.500 gramas; `1,500 g` representa uma quantidade fracionária. Uma referência redundante em compra nova não autoriza editar compras anteriores.
- **Conversa:** [respostas locais](../../src/conversa/respostas.rs) usam uma cópia provisória. Se a resposta precisar de interpretação, o modelo recebe o texto inteiro. A [entrada](../../src/conversa/entrada.rs) confere o alvo de complementos. O contexto da IA exclui cálculos e metadados internos.
- **Correções:** [trocas, remoções e realocações](../../src/conversa/correcao.rs) passam por prévia e confirmação textual. A realocação exige duas lojas existentes na mesma data, item inequívoco, origem com outro item e ausência de totais declarados por loja. Mudanças na prévia exigem nova confirmação. 👍 fica restrito a grafias.
- **Persistência:** o [SQLite](../../src/banco.sql) guarda a dificuldade por conta e [a conversa](../../src/conversa.rs) confere a revisão antes de aplicar uma alteração. A reentrega do mesmo ID recupera a resposta persistida.
- **Transporte:** uma interpretação por mensagem no máximo, sem retry automático do cliente. Permanecem Groq Free, `openai/gpt-oss-120b`, `reasoning_effort=low`, `temperature=0` e esquema estrito. O limite de geração de 1.024 tokens foi usado no ensaio externo; não integra o adaptador do bot.

## Evidência disponível

| Verificação | v0.4.0 | Candidata 2 |
|---|---:|---:|
| Testes Rust aprovados por modo | 37 | 104 |
| Matriz financeira simulada | 21/42 | 42/42 |
| Cenários abertos simulados | 112/128 | 128/128 |
| Fluxos críticos incluídos nos abertos | 8/12 | 12/12 |
| Antiga reserva, em reexecução conhecida | 26/32 | 32/32 |
| Contrastes adicionais, com propostas adversariais | 4/8 | 4/8 |

Os 32 casos da reserva já orientaram correções. Os oito contrastes adicionais incluem casos diferentes que falharam em cada versão. A aprovação nos testes próprios não elimina esses bloqueadores.

**Groq real:** três chamadas com mensagens fictícias e 4.126 tokens. Em F01 ambas registraram R$ 150,00 sem pergunta. Em F02, “Peguei 2kg de vazio no Sul a 45 o quilo”, a candidata recuperou R$ 45/kg e calculou R$ 90,00 no rascunho, mas perguntou novamente pela loja. A rodada parou antes do envio à v0.4.0 em F02. Só houve um par completo; faltam as conversas reais de vários turnos. [Mensagens, tempos, interpretações e respostas](REAL-5.md).

## O que falta antes de uma versão estável

| Prioridade | Falha reproduzida | Critério para considerar resolvida |
|---|---|---|
| Bloqueadora · X04, X05, X08 | Se a IA omite “desconsidere essa compra”, “isso é só uma simulação” ou “ignore essa compra”, ambas as versões podem gravar R$ 150. | Verificar a intenção na mensagem inteira, deixar compras e preferências intactas, evitar confirmação falsa e testar reentrega. Manter compras afirmativas e negações parciais válidas. |
| Bloqueadora · X02 | O nome “Mercado Mais” é tratado como pedido de acréscimo. | Registrar a compra simples de R$ 150 nessa loja sem perguntar pela base. Manter os controles de correção e acréscimo F10/F11. |
| Bloqueadora · F02 | A IA omitiu o campo da loja embora “no Sul” estivesse no texto e no trecho. | Recuperar a loja quando inequívoca e preservar a cotação. Reproduzir a saída original e testar filiais, leitura inventada, loja realmente ausente e duas lojas ambíguas. |
| Bloqueadora · retorno à v0.4.0 | Um rascunho `Escolher` impede a versão antiga de atender `/ultima` e `/cancelar`. | Versionar o formato, impedir retorno incompatível e validar migração ou conclusão segura das pendências, incluindo `efeito` e `subtotal_informado`. Conferir saldos antes e depois. |
| Conversa · M12, A05–08 | O aviso genérico pede a base mesmo diante de preço inválido. | Pedir apenas a informação útil, sem repetir dados válidos. Medir perguntas evitáveis em diálogos inéditos. |
| Validação | Amostra externa interrompida e ausência de nova reserva inédita. | Congelar a próxima candidata, repetir os controles locais e comparar os 12 pares reais em nova rodada autorizada. Avaliar com pessoas mensagens inéditas, correções, cancelamento e retomada. |

Meta de avaliação: zero erro financeiro, gravação indevida, sucesso falso, perda de fatos, duplicidade, vazamento, segunda chamada ou ciclo de perguntas. Metas propostas de uso: pelo menos 98% de compras simples corretas, 95% de conversas concluídas e até 5% de perguntas evitáveis. Uma amostra pequena não comprova essas taxas.

## Como verificar sem enviar mensagens

A tag `v0.6.0-rc.2` identifica o código testado. Os 32 arquivos do [manifesto da candidata 2](CANDIDATA-2.sha256) foram preservados, inclusive `Cargo.toml` e `Cargo.lock`, que ainda mostram `0.4.0`. A próxima candidata deve alinhar a versão do pacote antes de gerar seu próprio manifesto. A referência inicial dos relatórios é o commit restaurado `81c8fc5`, cuja árvore corresponde à v0.4.0.

Use uma cópia Git com histórico e tags, Linux, Rust estável, dependências do [guia de operação](../../OPERACAO.md), Python ≥ 3.11 e cache local do Cargo. Na raiz:

```sh
umask 077
export CARGO_NET_OFFLINE=true
sha256sum -c docs/v0.6.0/CANDIDATA-2.sha256
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo test --release --locked
cargo build --release --locked
python3 -B docs/v0.6.0/test_bateria.py -v
python3 -B docs/v0.6.0/test_etapa5.py -v
python3 -B docs/v0.6.0/resumo_real.py
```

Os testes ignorados fazem chamadas externas. Não use `--ignored` em bloco. As verificações adicionais abaixo usam bancos sintéticos, arquivos locais e, quando necessário, HTTP em loopback. Não exigem chaves.

```sh
python3 -B docs/v0.6.0/comparar_local.py --restaurada
python3 -B docs/v0.6.0/comparar_local.py
python3 -B docs/v0.6.0/reproduzir_5.py
python3 -B docs/v0.6.0/contrastes_5.py
python3 -B docs/v0.6.0/compatibilidade.py
```

`contrastes_5.py` imprime as diferenças por cenário; confira as linhas mesmo com saída zero. `compatibilidade.py` termina com falha esperada ao testar o retorno à v0.4.0. `reproduzir_5.py` reprocessa as três saídas observadas, sem completar pares ausentes. Preserve os arquivos de `rodada-5/` como registro histórico.

## Documentos de apoio

- [Diagnóstico inicial e critérios](BASELINE.md) · [Matriz de turnos](MATRIZ.md) · [Cenários abertos](ABERTOS.md)
- [Integridade financeira](INTEGRIDADE.md) · [Recuperação de informações](RECUPERACAO.md) · [Continuidade e confirmações](CONTINUIDADE.md)
- [Primeira reserva](RESERVA.md) · [Reexecução conhecida](REEXECUCAO.md)
- [Planejamento original do ensaio](ENSAIO-5.md) · [Resultados reais](REAL-5.md) · [Diagnóstico e recomendações](RESULTADOS-5.md)
