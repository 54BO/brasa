# Etapa 3 · entradas simples e preservação dos fatos · 26/12/2026

Branch `dev/brasa-v060`, HEAD durante a avaliação `81c8fc5cafeb1406b5e2ff3aaaa892880aeb9e4f`. Árvore do HEAD igual à `v0.4.0`. **Antes** é a candidata local da [etapa 2](INTEGRIDADE.md), incluindo arquivos sem commit. O HEAD sozinho não reproduz esse estado. Rust e Cargo 1.100.1, manifestos 0.4.0, esquema SQLite 4. Preservados os casos, oráculos e traços da [1A/1B](BASELINE.md), inclusive as divergências históricas.

## Decisões e funcionamento

1. **Transporte.** Mantidos [esquema e adaptador](../../src/ia.rs), [instrução](../../src/instrucao.txt) e limite `FnOnce`. As quatro falhas abertas da 1B já chegavam ao domínio com o esquema atual. As duas propostas `duvida: "valor"` da 1A pertencem a outro contrato. Conservamos a recusa por formato. O teste equivalente da etapa 3 usa `pergunta: "Quanto pagou?"` no contrato 0.4.0. Não há tradução de esquemas, preenchimento de chaves ausentes ou repetição da chamada em produção.
2. **[Normalização](../../src/evidencia/normalizacao.rs).** Após a leitura, comparar sequências contíguas de palavras e números. Uma abreviação de unidade ou outra grafia decimal só substitui o trecho proposto quando há uma fonte única equivalente. Usar os termos do original para conferir o lote. Números em JSON permanecem decimais. Posições redundantes em `nova` só podem coincidir com as do próprio lote; são descartadas antes da numeração interna. Operação de edição em `nova` é conflito.
3. **[Evidência](../../src/evidencia.rs).** `3 e meio kg` consome a parte inteira como quantidade, sem reutilizá-la como preço, data ou filial. Verificar o sinal na mensagem inteira. Uma linha usa o texto completo; várias mantêm a [separação por faixa, loja e total](../../src/evidencia/lote.rs). Se faltar preço após a conferência de uma compra nova, retirar base e cotação sem suporte. Preço presente com base incerta continua exigindo esclarecimento.
4. **[Decisão de domínio](../../src/conversa/entrada.rs).** Admitir pedidos finais `, anota?`, `, pode anotar?` e `, consegue anotar?` após relato afirmativo de compra feita. Bloquear hipóteses, dúvida e negação nos controles. Para uma nova de uma linha com local, produto, quantidade e unidade, a pergunta reconhecida de preço ausente permite guardar os fatos. Rust formula a pergunta e nunca repete instruções da proposta. Se a proposta questionar uma compra já completa, pedir esclarecimento.
5. **Alvo e espécie.** Uma resposta simples de preço pode herdar a loja e a linha da pergunta `Preco(a,n)` depois da conferência do valor. Referências explícitas devem concordar. O contexto não permite atribuir o preço de outro produto ou de outra loja à linha pendente. No complemento `, de boi` e nas demais espécies reconhecidas, conferir corte genérico, família e variante no catálogo. [Aplicar](../../src/conversa/correcao.rs) sobre cópia em memória. Manter quantidade, unidade, data e local, mesmo se o extrator omitir o nome no complemento. Só [concluir](../../src/conversa.rs) depois de validar o conjunto.

**Acordado com o usuário:** em g/ml, de um a três algarismos sem zero inicial, ponto e três algarismos representam milhar (`1.500 g` = 1.500 gramas). `1,500 g`, `0.500 g` e `1.500 kg` mantêm leitura decimal. Uma proposta incompatível é recusada. Isso afeta 396 textos sintéticos de [calculos_14784](../../src/aceite.rs): 3 quantidades × 2 unidades × 33 preços × 2 bases. Para expressar frações, usar `1,001`, `1,999` e `13,678` nesses textos. Mantidos o arquivo original da 0.4.0, as propostas numéricas, os 14.784 cálculos e todas as asserções. Um contador confere os 396 textos. Controles separados exercitam as seis combinações de grafias originais com ponto e unidades, com proposta decimal incompatível e com o milhar correto.

## Ensaios

[16 testes novos](../../src/recuperacao.rs), cada um por HTTP bruto em `127.0.0.1` com o adaptador real e por leitura interna, passando por `receber` e SQLite em memória. A entrada JSON dos testes HTTP declara explicitamente todos os campos. Erro interno e HTTP 503, campo estranho, preço como string, alvo, variante ou valor contraditório preservam compra e pendência nos controles. A comparação de [estado](../../src/financeiros.rs) inclui linhas, rascunhos, vínculos, origens e preferências. Cada envio desses testes exige uma interpretação e cada reentrega exige zero, mesma resposta e mesmo estado.

Na cópia da etapa 2 com os testes novos, **13 falharam e 3 passaram por caminho**. Já passavam `perguntas_negacoes_sinais_e_escopo`, `duas_lacunas_sem_alvo` e `fracao_nao_usa_filial_ou_valor_negado`. Este último detectou uma regressão intermediária: o número de `Loja 3` pôde integrar `3 e meio`, e uma negação de produto pôde ser ignorada. Ambos os controles foram corrigidos. Também foram corrigidas na revisão a recusa de trecho vazio de linha única nas reentregas, a resposta de CON14 e a aceitação de variante sem evidência.

Outros contraexemplos reproduzidos: antes, uma proposta de 1,5 g para `1.500 g` por R$ 27 gerava R$ 18.000/kg. Com sal já precificado e arroz pendente, `o sal foi 35 o quilo` concluía indevidamente o lote com o preço no arroz. Com o mesmo produto em duas lojas, mencionar a outra loja podia alterar o rascunho. Os testes agora exigem preservação integral nesses conflitos.

## Resultados locais

| Controle | Etapa 2 | Etapa 3 |
|---|---:|---:|
| Suíte Rust em cada modo (debug e release), 2 externos ignorados | 57 passaram | 73 passaram |
| Novos testes isolados em cada caminho | 3/16 | 16/16 |
| FIN01–20 e bifurcações, 68 turnos | 42/42 | 42/42 |
| CON14 e CON14b | 2/2 | 2/2 |
| 1A, turnos executados | 76/82 | 79/82 |
| 1A, extrações históricas fictícias | 31/31 | 31/31 |
| 1A, fluxos principais | 11/12 | 12/12 |
| 1B aberta, cenários completos (188 turnos) | 124/128 | 128/128 |

As contagens da 1A/1B coincidem por HTTP simulado, validação isolada e injeção no domínio. As rotas e os F01–12 compartilhados não se somam. Comparação por turno dos arquivos `1A.jsonl` e `1B.jsonl` nas pastas `brasa-local-vd55f49y` e `brasa-local-f_ni5yyz`: propostas e chamadas iguais antes e depois; 75 chamadas simuladas por caminho na 1A, 156 na 1B, máximo de uma por mensagem. Só mudaram resposta e estado nos IDs abaixo:

| Turno | Primeira divergência antes | Depois |
|---|---|---|
| F03.2 (ambas), sem_especie.2 (1A) | O preço passava pela evidência; a aplicação exigia repetir o corte ou tratava o complemento como troca. | 7 kg de costela bovina no Mercado Sul, 24.500 centavos, com e sem nome na proposta. |
| expressao.1 (1A), I11.1 (1B) | Bloqueio pelo `?` final. | 15.000 no Sul e 3.500 no Box 4. |
| S10.1 (1B) | Ponto em `1.500 g` interpretado como separador decimal. | 1.500 gramas, 2.700 centavos, R$ 18/kg. |
| I07.1 (1B) | Em `3 e meio kg`, só a fração chegava à comparação com a quantidade. | 3,5 kg de acém, 10.500 centavos. |

**Três divergências preservadas na 1A.** `duvida.1` e `combinado.1` esperam pendência, mas o campo desconhecido é recusado sem mutação. Em `escopo.2`, pela decisão anterior de FIN13, só muda `rascunhos`: pergunta Sul ou Norte, mantendo os 23.000 centavos. Nenhum novo erro financeiro, perda de linha, sucesso falso, duplicação ou regressão básica observado na rodada final. A 1B aprova preservação em G04.2–3, mas a pergunta ainda se repete sem progresso. Tratar na etapa 4.

Os exemplos reconhecidos de pedido, preço e espécie são restritos; mensagens livres e abreviações ambíguas ainda podem exigir esclarecimento. A etapa não implementa a estratégia de continuidade, alternativas após dificuldades ou novos comandos. Sem consulta ou execução da reserva. Não houve validação ao vivo ou humana. Os números medem somente os cenários simulados, sem estimar o desempenho da Groq. Sem acesso ao piloto, credenciais, dados reais ou serviços externos. Sem commit, publicação ou deploy.

## Reprodução local

Na raiz do worktree, com cache local. Executar a sequência em cada estado, com diretórios exclusivos. O comparador copia os fontes locais e fixtures explícitas para uma pasta privada; `--restaurada` e `--testes-antes` comparam com a 0.4.0 e não representam o início da etapa 3.

```sh
umask 077
export CARGO_NET_OFFLINE=true
export TMPDIR="$(mktemp -d "$HOME/brasa3-XXXXXXXX")"
export CARGO_TARGET_DIR="$TMPDIR/dev"
git status -sb
git rev-parse HEAD HEAD^{tree} v0.4.0^{tree}
git worktree list
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo test --release --locked
cargo build --release --locked
python3 -B docs/v0.6.0/comparar_local.py
git diff --check
```

Antes da produção, `cargo test --locked -q recuperacao` falhou em 8 dos primeiros 10 testes. Para repetir com a suíte nova completa, foi preparada uma cópia privada com `git archive 81c8fc5` dos manifestos, catálogo, `src` e quatro fixtures 0.4.0 do comparador; sobrepostos os `.rs` locais da etapa 2, a fixture `financeiros.json` e a instrumentação de teste (declaração de `mod recuperacao` e visibilidade de `financeiros::estado`). Nessa cópia, repetir o teste com a lista de `ambos` reduzida a `[false]` e depois a `[true]`, para que a primeira falha não interrompa a segunda rota. Target próprio. As pastas de ensaio são temporárias. Na candidata, `cargo test --locked -- recuperacao financeiros propriedades` exercita os dois caminhos e a suíte financeira.

Formatação, Clippy com avisos como erros, testes debug/release, build release e `git diff --check` passaram antes e depois. Na candidata, 36/36 no recorte de recuperação, financeiros e propriedades. Conferidos também arquivos novos, versão, manifestos, contrato e esquema. Não executar o binário ou os testes ignorados.
