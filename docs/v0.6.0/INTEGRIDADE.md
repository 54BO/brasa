# Etapa 2 · integridade financeira · 26/12/2026

Branch `dev/brasa-v060`, HEAD durante a avaliação `81c8fc5cafeb1406b5e2ff3aaaa892880aeb9e4f`, árvore inicial igual à `v0.4.0` (`ff34a7c2b75b00342afb528dd132295af0ee3813`). Rust 1.100.1, Cargo 1.100.1, cache local. Manifestos 0.4.0, esquema SQLite 4, `src/instrucao.txt`, `src/ia.rs` e interface `FnOnce` preservados.

## Evidência e reprodução

- [Roteiros](financeiros.json): os 44 objetos do `docs/v0.5.0/casos.json` contido em `v0.5.1:docs/v0.5.0/v041.patch`, SHA-256 do arquivo extraído `459b9de9d429d42ef739a522337faa645f8f22cfce62b5a45acfe3de3af0efa0`. As 42 variantes FIN coincidem com as correspondentes na tag. Mais dois controles de instrução e sucesso falso, CON14 e CON14b. O patch foi aberto em cópia privada para revisão individual. Não foi aplicado ao worktree.
- [Testes financeiros](../../src/financeiros.rs): executor derivado daquele recorte, com asserções adicionais. Injeta leitura interna em `receber`; por turno verifica chamada, resposta persistida, pendência, somas das duas views, campos selecionados e reentrega após restauração em memória. Em recusas e pendências compara compras, vínculos, origens e preferências. Verifica as duas linhas, data e origem em FIN02, FIN13, FIN14c, FIN17 e FIN20. Há testes independentes com propostas conflitantes, confirmação com divergência injetada na outra loja e duas contas intercaladas.
- [Propriedades](../../src/propriedades.rs): referência racional e variações de preço do recorte histórico. 15.000 entradas, equivalência de massa/volume, incompatibilidade de dimensões, limites e 320 formas textuais. Permanecem os 14.784 cálculos, 5.721 variações de catálogo, 1.800 reentregas em 120 contas, isolamento, rollback da segunda loja, reinício e HTTP simulado da suíte 0.4.0.
- [Comparador](comparar_local.py): reutiliza a instrumentação e os oráculos da [1A e 1B](BASELINE.md) em diretório temporário novo por execução. `--restaurada` extrai somente os caminhos necessários da tag 0.4.0. Sem argumento copia fontes locais, manifestos e fixtures explícitas. Em ambos os modos gera `1A.jsonl` e `1B.jsonl` na pasta impressa, sem alterar os traços históricos. HTTP fictício em loopback, validação isolada e injeção no domínio, sempre SQLite sintético. Confere a paridade dos dois primeiros caminhos e o limite de uma chamada. Não importa nem executa a reserva.

No worktree, em shell local:

```sh
umask 077
export CARGO_NET_OFFLINE=true
export TMPDIR="$(mktemp -d "$HOME/brasa2-XXXXXXXX")"
export CARGO_TARGET_DIR="$TMPDIR/dev"
python3 -B docs/v0.6.0/comparar_local.py --restaurada
# Falha esperada: apenas os novos módulos de teste sobre a base intacta.
python3 -B docs/v0.6.0/comparar_local.py --testes-antes
```

```sh
cargo test --locked -- financeiros propriedades
python3 -B docs/v0.6.0/comparar_local.py
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo test --release --locked
cargo build --release --locked
git diff --check
git status -sb
```

Suítes originais antes das correções: **37 passaram e 2 externos ignorados** em cada modo. Os primeiros 11 testes acrescentados rodaram antes de tocar na produção (9 falharam). Novos contraexemplos foram executados durante a revisão; a repetição com todos os 20 testes novos na base isolada deu **17 falhas e 3 aprovações**. Referência racional, fonte original única e proteção contra usar o total como preço do último item já passavam na base. Na candidata: **20/20 novos, 57 passaram e 2 externos ignorados** por modo. Antes e depois passaram formatação, Clippy com warnings como erros, build release e diff.

## Resultado por falha

| Controle | Antes | Depois local |
|---|---|---|
| FIN01, FIN01b | Ambos gravaram 40.000 | Correção deixa 24.000 em uma linha; adição contraditória preserva 16.000. FIN02 mantém o original e soma 40.000. |
| FIN02b, FIN030, FIN031, FIN032 | Pendências indevidas | Sem adição, edição ou rascunho novo. |
| FIN040, FIN042 | 8.000 em vez de 16.000 | 16.000 com cotação válida; conflito explícito de base bloqueado. FIN041 preservado. |
| FIN05, FIN06, FIN06b | Recusa sem comparar | Cotação e subtotal compatíveis concluem; diferença de 1.000 fica pendente, retificação do total ou da cotação conclui em 16.000 ou 15.000. |
| FIN09b, FIN16b | Conteúdo virou preço; preço negado virou pendência | Ambos bloqueados. |
| FIN13, FIN13b | Escolha da loja perdida; lojas invertidas | Escolha pendente e depois 31.000; troca de lojas bloqueada mesmo com soma correta. |
| FIN14, FIN14c | Recusa por posição | 27.000 e 38.000 nas linhas corretas. FIN14b continua bloqueado. |
| FIN17, FIN17d | Pendência indevida; produto indevido com soma correta | Edição + adição = 27.500; produto fora de escopo bloqueado. FIN17b preserva a compra até cancelar; FIN17c bloqueia preço de outra linha. |
| FIN19, FIN20 | Pergunta sem pedir preço; total geral não resolvido | Solicita preço/base sem usar média; após retificar o conjunto, 4.500 na mesma origem. |
| CON14, CON14b | Resposta fora do critério; gravação de 1.000 | Sem sucesso falso e sem lançamento. |

Os demais 21 FIN já passavam, incluindo base incerta, mudança de quantidade, conversões, arredondamento dos dois lados do meio centavo, ausência de rateio e limite de 12 linhas. Total **21/42 → 42/42**, 68 turnos FIN na candidata, 60 chamadas simuladas previstas, mais dois turnos CON. Cada falha na base é contabilizada no primeiro turno divergente.

## Comparação pareada, sem reserva

Mesmos resultados nos três caminhos; H e V também coincidem nos pares de estado, contexto, resposta, chamadas e leitura. A execução candidata registrou 75 chamadas simuladas por caminho na 1A e 156 na 1B. Nenhuma segunda chamada, perda de linha em gravação, nova repetição ou confirmação de sucesso nos turnos divergentes. As pastas temporárias da base e da candidata foram `brasa-local-5dx789bu` e `brasa-local-rtgfn5ib`. Os roteiros F estão nas duas comparações e não devem ser somados.

| Comparação | Restaurada | Candidata | Divergências da candidata |
|---|---:|---:|---|
| 1A, turnos executados (dois condicionais dispensados) | 72/82 | 76/82 | F03.2, expressao.1, duvida.1, combinado.1, sem_especie.2, escopo.2 |
| 1A, extrações originais fictícias | 31/31 | 31/31 | Nenhuma |
| 1A, fluxos principais | 8/12 | 11/12 | F03.2 |
| 1B, cenários abertos (188 turnos) | 112/128 | 124/128 | S10.1, I07.1, I11.1, F03.2 |

- 1A recuperou F06.2, F09.1, F10.2, adicao_negada.2 e historico_fin01.2. Só `escopo.2` passou a divergir: mudou unicamente `rascunhos`, mantidos 23.000 centavos. Na 1B nenhuma divergência nova. Recuperados S18.1, M02.1, M03.1, M05.1, M06.1, M09.1, M10.1, E09.2, A04.1, F06.2, F09.1 e F10.2. E09 conserva 8.000, A04 não grava, F09 registra 16.000 e F10 deixa uma linha de 24.000. F11 manteve duas linhas e 40.000.
- Na revisão intermediária, “dúzia” deixou de coincidir com a unidade sem acento (I16.1), e o total dentro do último trecho pôde virar preço da linha. Ambos corrigidos e reexecutados. Também reproduzida e bloqueada a resposta local “não, a segunda não foi 30” que concluía a compra. Outros controles cobrem número de filial/data como preço, cotação incompatível, embalagem alterada, soma geral/loja omitida, produto trocado, comparação, edição vazia e sinal antes de `R$`.
- Pendências anteriores: `1.500 g`, `3 e meio kg` e `anota?` não geram lançamento. F03.2 e `sem_especie.2` mantêm o rascunho com preço pendente. `expressao.1` é recusada; `duvida.1` e `combinado.1` usam campo fora do esquema 0.4.0. G04.2–3 ainda repete a pergunta sem progresso, apesar de cumprir o oráculo de preservação. Tratar entradas na etapa 3 e continuidade na 4. Nenhum bloqueador financeiro observado na rodada final; sem autorização para ativar.

## Decisões e limites

- Por decisão do usuário, FIN13 guarda a correção pendente, aceita a loja em resposta curta e preserva as compras ativas. O oráculo mais restritivo de `escopo.2` continua intacto e acusa alteração do rascunho. Também autorizado: em `aceite::f05_f06_f07`, explicitar “de produto” em três mensagens que só tinham embalagem e preço. Todas as asserções de cálculo foram mantidas. `financeiros::produto_sem_nome` exercita os três textos originais com produto injetado e exige bloqueio.
- Valores monetários em centavos, quantidades em milésimos e cálculo racional com intermediários verificados. Arredondamento uma vez por subtotal. Soma de até 12 subtotais de no máximo 1.000.000.000 cada cabe em `i64`; a fronteira de escrita também soma com `checked_add`. `subtotal_informado` é interno ao rascunho, excluído do contexto e retirado após conferência para não congelar correções futuras. O estado pendente `Escolher` é novo. Não há migração ou ensaio de compatibilidade reversa de rascunhos novos com o binário antigo.
- O vínculo entre trechos e lojas usa posições no texto. Sobreposição, evidência conflitante, fragilidade de escopo ou total indistinguível do preço da última linha podem exigir reformulação. A conferência de variantes e intenções cobre formas testadas do português. A suíte não demonstra exatidão para toda mensagem livre. A transação existente continua protegendo escrita, resposta e revisão por conta.
- Nenhuma avaliação de modelo ao vivo, Telegram, piloto, dado real ou serviço externo. Resultados de simulação não estimam a taxa de sucesso externa. Sem publicação, commit ou deploy.
