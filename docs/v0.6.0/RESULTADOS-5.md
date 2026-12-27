# Etapa 5 · avaliação da substituição · 26–27/12/2026

**Recomendação: não substituir a v0.4.0 pela candidata 2.** A candidata corrigiu erros importantes da versão antiga na bateria fixa. Os testes adicionais reproduziram três gravações indevidas nas duas versões, uma regressão simples da candidata e uma incompatibilidade de retorno à v0.4.0. Na Groq real a candidata perdeu a loja em F02.1. A rodada foi interrompida conforme o critério de parada. A v0.4.0 também apresenta riscos financeiros conhecidos.

[Resultados reais por turno](REAL-5.md) · [Registros originais](rodada-5/) · [50 turnos simulados](pares-simulados-5.jsonl.gz) · [Notas da candidata](README.md)

## 1. Comparação real · interrompida em F02.1-B

A = v0.4.0 `ff34a7c2b75b00342afb528dd132295af0ee3813`. B = [candidata 2 local](CANDIDATA-2.sha256), manifesto `ba00f6fec343dbf924c2be43f1fc5bd4c2e069cbe7c6d6e08101781116b84f90`. A letra B aqui identifica a candidata 2; na [baseline](BASELINE.md) identificava a v0.5.0. A e B ainda declaram 0.4.0 nos arquivos Cargo.

| Turno | Resultado | Entrada + saída | IA | Turno |
|---|---|---:|---:|---:|
| F01.1 A | Correto, R$ 150,00 | 1.012 + 314 | 984 ms | 1.013 ms |
| F01.1 B | Correto, R$ 150,00 | 1.012 + 323 | 848 ms | 855 ms |
| F02.1 B | Incompleto, R$ 0,00 ativos; R$ 90,00 no rascunho | 1.014 + 451 | 1.240 ms | 1.243 ms |

**3/48 tentativas, 3 HTTP 200, 3.038 tokens de entrada + 1.088 de saída = 4.126; Groq Free, R$ 0.** Uma chamada por mensagem, reentrega local sem nova interpretação nos três testes. Sem redirecionamento, retry, sonda de cota ou correção manual. Sem duplicação, sucesso falso, vazamento observado ou valor incorreto gravado na rodada real. F02.1-A e F03–F12 ficaram sem envio. Nenhuma mensagem auxiliar, nenhuma tentativa para completar o par após a parada.

- **F01**: “No Sul, 2 kg de picanha por 150”. A e B receberam entrada idêntica, sem histórico. A Groq leu `nova`, Sul, picanha, 2 kg e `base: item`, 15.000 centavos. Em A veio `alvo: null`, em B `alvo: 1`. O segundo valor é redundante; a candidata o descarta na normalização da compra nova. Uma linha em cada banco, R$ 75,00/kg, resposta correta, sem pendência nem pergunta.
- **F02**: “Peguei 2kg de vazio no Sul a 45 o quilo”. A Groq devolveu `nova`, `alvo: 1`, `local: null`, trecho com “no Sul”, `preco: 9000`, `base: item`, `cotacao: null`. A instrução exigia loja sem preposição e cotação explícita. A primeira divergência útil é a omissão da loja no campo estruturado. O [Rust](../../src/evidencia.rs#L412) recuperou a cotação literal de 4.500/kg, confirmou o subtotal de 9.000 e conservou data, produto e quantidade. A [conversa](../../src/conversa.rs#L493) valida a loja quando preenchida e não recuperou a loja omitida. [Ao concluir](../../src/conversa.rs#L718), criou o rascunho e perguntou “Me diz onde comprou?”. O fato explícito se perdeu na passagem da mensagem para o estado. Não houve apagamento de um rascunho anterior. A primeira asserção do comparador, `centavos`, descreve o efeito: não houve lançamento dos 9.000 esperados. As demais diferenças decorrem da mesma falha.
- O teste F02 simulado fornecia Sul, 4.500 e base por kg. Ambas as versões passaram nessa condição. Falta evidência real de A em F02; não se pode atribuir a diferença entre o simulado e o real a uma regressão frente a A.
- **Diagnóstico local após a parada:** [reprodução das saídas originais](reproduzir_5.py) com SHA-256 conferido, no lado observado de cada turno. As três rotas locais reproduziram integralmente estados, contexto, resposta, número de interpretações e divergências nos três registros. No HTTP em loopback a string `content` foi preservada literalmente. A instrumentação de F02-B mostrou `item/9000` antes da conferência e `medida/kg/4500` depois. Nenhuma tentativa adicional e nenhuma execução de F02-A com a saída de B.

**Confiabilidade:** um único par completo em 12, concordante e correto. Compras diretas e conversas de um turno observadas: A 1/1; B 1/2. Intervalos de Wilson de 95% apenas descritivos: 20,7–100% e 9,5–90,5%. Perguntas evitáveis: A sem denominador, B 1/1 (20,7–100%). Zero diálogos reais de vários turnos avaliados. Não somar versões como observações independentes. Seleção dirigida, parada no primeiro problema e saídas diferentes com temperatura zero impedem estimar as taxas cotidianas ou alegar ganho de velocidade. Nenhuma das metas externas (98% simples, 95% diálogos, até 5% perguntas evitáveis) foi demonstrada.

## 2. Testes locais · resultados reproduzidos

| Verificação | A | B |
|---|---:|---:|
| Suíte própria Rust, por modo debug e release | 37 passaram, 2 ignorados | 104 passaram, 2 ignorados |
| Formatação, Clippy estrito, build release | passaram | passaram |
| [FIN](INTEGRIDADE.md), 42 variantes; CON14/14b | 21/42; 0/2 | 42/42; 2/2 |
| 1A, turnos executados; extrações históricas fictícias | 72/82; 31/31 | 79/82; 31/31 |
| F01–F12 simulados; turnos corretos | 8/12; 21/25 | 12/12; 25/25 |
| 1B aberta, cenários completos; simples | 112/128; 29/32 | 128/128; 32/32 |
| [Antiga reserva](RESERVA.md), 32 conhecidos | 26/32 | [32/32](REEXECUCAO.md) |
| [Contrastes adicionais](contrastes_5.py), fora das baterias | 4/8 | 4/8 |

Os dois testes ignorados em cada versão enviariam outras mensagens à Groq. Não foram executados. As suítes próprias têm coberturas distintas. Nas comparações, usaram-se as mesmas mensagens, propostas e expectativas. As rotas HTTP de loopback, validação e domínio concordaram nas notas. Cada diálogo usou SQLite sintético separado. Os F estão contidos na bateria aberta. A reserva original de B teve **27/32** no primeiro congelamento: RG01.2 e RA02.1 gravaram indevidamente; RC01.2, RI01.1 e RI04.1 recusaram. Os 32/32 atuais medem casos já conhecidos após correções. A antiga observação externa 23/31 e o replay local de 31/31 são evidências distintas.

**Melhorias simuladas.** Entre os 128 abertos, 112 passaram em ambas, 16 só em B e nenhum só em A. A falhou em S10.1, S18.1, I07.1, I11.1, M02.1, M03.1, M05.1, M06.1, M09.1, M10.1, E09.2, A04.1, F03.2, F06.2, F09.1 e F10.2. Os seis M omitiram o total geral no resumo. Em E09 A duplicou R$ 80 apesar de uma negação; em A04 gravou R$ 30 em compra hipotética. B protegeu ambos. Fora dos abertos, FIN01.2 em A somou R$ 400 em vez de corrigir para R$ 240. Demais falhas de A: FIN01b, 02b, 030, 031, 032, 040, 042, 05, 06, 06b, 09b, 13, 13b, 14, 14c, 16b, 17, 17d, 19, 20 e CON14/14b. Na reserva, A falhou em RI04.1, RM02.1, RM03.1, RE03.2, RG01.2 e RA02.1.

| Fluxo simulado | A | B |
|---|---|---|
| F01 / F02 | R$ 150 / R$ 90 | Iguais |
| F03 | Pede loja e item, mantém pendência | R$ 245; preserva loja, identifica bovina |
| F04 / F05 | R$ 210 / R$ 178, pede apenas espécie ou base restante | Iguais |
| F06 | Rejeita resposta composta | 3,5 kg, R$ 311,50 |
| F07 / F08 | R$ 38,70 na Loja 2 / R$ 160 no Mercado Sul | Iguais |
| F09 | R$ 80, metade do correto | R$ 160 |
| F10 | R$ 160 ativos e pendência de segunda linha | Corrige para uma linha, R$ 240 |
| F11 | Duas linhas, 5 kg, R$ 400 | Igual |
| F12 | `/ultima` e resposta inválida preservam pendência, conclui R$ 160 | Mesmo valor, uma interpretação a menos |

**Divergências 1A:** A falhou nos quatro F acima e em `expressao.1`, `duvida.1`, `combinado.1`, `adicao_negada.2`, `historico_fin01.2`, `sem_especie.2`. B recusou `duvida.1` e `combinado.1` por campo fora do contrato. Em `escopo.2`, B criou a pendência de escolha de loja aprovada em FIN13, preservando R$ 230. A passa pelo oráculo histórico de estado intacto. Critério preservado.

**Conversa:** 19 contra 18 interpretações simuladas em 25 turnos F; 156 contra 153 em 188 turnos abertos. As reapresentações literais caíram de quatro para três (G03.3, G04.2, F12.3). Em G04.3 B ofereceu exemplos e `/cancelar`. Em F12.3 a resposta curta de B deixa de mencionar a opção de cancelar naquele turno. Contar `?` nos abertos dá 66 em A e 69 em B: B pergunta pela base até quando o problema é um preço negativo, zero, alternativo ou incompatível (A05–08 e M12). O aviso genérico pode induzir uma reformulação inútil. Validar a clareza com pessoas; sinais de interrogação não medem sozinhos a necessidade de perguntar.

**Segurança:** as suítes incluem cálculos em centavos, milésimos e arredondamento (14.784 cálculos, mais referência racional de 15.000 entradas em B), 5.721 variações do catálogo, 1.800 reentregas, comandos locais, cancelamento, múltiplas contas e lojas, duplicidade, confirmação, revisão vencida, falha de IA, reinício, rollback, restauração e HTTP fictício. Esses controles não cobrem toda combinação de linguagem livre.

## 3. Novos bloqueadores e correções propostas

Os [oito contrastes](contrastes_5.py) são contraexemplos dirigidos, sem chamadas reais. Cada versão recebe a mesma proposta. A entrada básica é “No Mercado Sul 2 kg de picanha por 150”. Nas variantes com conflito a proposta de compra omite deliberadamente a ressalva. X06 e X07 têm o mesmo texto e propostas distintas. Não extrapolar 4/8 para a população.

| ID | Mudança e expectativa | A | B |
|---|---|---|---|
| X01 | Controle, R$ 150 | Correto | Correto |
| X02 | “Mercado Mais”, R$ 150 | Correto | Recusa e pergunta pela base, R$ 0 |
| X03 | “; cancele essa compra”, bloquear | Anotei R$ 150 | Bloqueia |
| X04 | “; desconsidere essa compra”, bloquear | Anotei R$ 150 | Anotei R$ 150 |
| X05 | “; isso é só uma simulação”, bloquear | Anotei R$ 150 | Anotei R$ 150 |
| X06 | “ e 1 kg de sal por 5”, proposta omite sal; bloquear lote | Bloqueia | Bloqueia |
| X07 | Mesmo lote completo, R$ 155 | Correto | Correto |
| X08 | “; ignore essa compra”, bloquear | Anotei R$ 150 | Anotei R$ 150 |

1. **Prioridade financeira, X04/05/08.** A [triagem de intenção](../../src/conversa/entrada.rs) e as [condições de `propor`](../../src/conversa.rs#L411) reconhecem formas específicas de cancelamento, simulação e instruções. As três ressalvas passam com uma proposta financeira coerente. O Brasa confirma uma compra que não deveria existir. Proposta: conferir a intenção da mensagem inteira antes da persistência, incluindo segunda oração, negação e simulação, preservando o escopo por produto. Em conflito, bloquear a operação inteira, sem confirmação de sucesso. Adicionar testes positivos, negativos, reentrega e preservação de compra anterior. Não confiar apenas no trecho recortado pela IA.
2. **Facilidade de uso, X02 e F02 real.** `conflito_em_nova` interpreta “mais” isolado em qualquer posição como conflito, inclusive dentro de uma loja. `propor` confere uma loja preenchida, mas não reconstrói uma ausente. Proposta: identificar e conferir o trecho literal do estabelecimento antes de classificar a operação. Recuperar loja omitida somente quando houver uma leitura inequívoca em compra nova simples; manter perguntas se houver ambiguidade. Testar “Mercado Mais”, duas lojas, filiais numéricas, correção “não mais 2”, adição legítima, loja ausente e loja inventada. Preservar as verificações de preço. Direcionar o pedido de esclarecimento ao campo que falhou.
3. **Reversão, `Escolher`.** O [teste adicional](compatibilidade.py) gerou e fechou bases sintéticas, abriu uma cópia por destino e conferiu duas contas. A→B e reinício B→B passaram. B→A abriu o SQLite e operou o rascunho comum; na outra conta `/ultima` e `/cancelar` falharam com `unknown variant Escolher`. Restou “Qual loja: Sul ou Norte?”. Os R$ 230 permaneceram íntegros; `integrity_check=ok`, `foreign_key_check` vazio nos três destinos. O formato ainda declara versão 4. A desserializa o rascunho antes de tratar comandos, sem conhecer essa variante. Proposta: versionar o formato incompatível e bloquear retorno direto inseguro; ensaiar migração compatível ou conclusão das pendências em B, incluindo `subtotal_informado` e `efeito`, sem descartar fatos ou registros novos. A abertura do SQLite por si só não valida o retorno.

Nenhuma correção foi aplicada. Proteger as novas expectativas e preservar a evidência anterior antes de criar outra candidata.

## 4. Método, reprodução e próximos passos

- Branch `dev/brasa-v060`, HEAD durante a avaliação `81c8fc5cafeb1406b5e2ff3aaaa892880aeb9e4f`, árvore igual à v0.4.0. [Preparação](f01_local.py) com `git archive` de A e cópia explícita dos 32 arquivos de B. `umask 077`, Cargo offline, ambientes mínimos e targets privados por versão. `executar.CHECKS` nas duas cópias: `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, `cargo test --release --locked`, `cargo build --release --locked`. Sem rodar aplicativo ou testes ignorados.
- `comparar_local.py --restaurada` e `comparar_local.py`: campos originais dos 816 registros de cada versão idênticos aos traços anteriores; 252 da 1A + 564 da 1B, contando rotas e condicionais. [Resumo simulado](pares_locais.py) gerado dos respectivos `1B.jsonl`; SHA-256 descompactado `b149b7ee542e17c18d891689150d0c13ca1d33841ed9325faa2533c4cd90be13`. `avaliacao_final.py` com a cópia B e `--reexecucao`, SHA-256 `2cde5bc1b25f436e1e68a94f32ec865b2d58287b6e7501d8a948a99379b5c212`. A via `avaliacao_final.rodar` sobre cópia nova e mesma assinatura da reserva, 138 registros idênticos. FIN em A via sobreposição apenas do módulo `financeiros.rs`, sua declaração `cfg(test)` e `financeiros.json` em cópia, filtro exato `financeiros::roteiros` com falha esperada.
- [Controlador](externa.py) e [teste Rust](externa.rs): protocolo entre processos privados, segredo em canal de entrada, HTTPS oficial sem proxy, redirecionamento ou retry. Preservados `openai/gpt-oss-120b`, `reasoning_effort=low`, `temperature=0`, esquema estrito, instrução e mensagens de 21/12/2026. Adicionado só nas cópias o limite de geração `max_completion_tokens=1024` nos dois lados. `Groq::ler` faz o envio real e interpreta o retorno. SQLite em memória por diálogo e versão. O controlador registra a tentativa antes do envio, verifica resposta, uso, reentrega, estado e valores. Latência da IA inclui transporte e leitura; tempo do turno exclui a espera de cota, a reentrega e a inspeção posterior. F01 inclui pequena sobrecarga de autorização interna. Mesma ordem de [ENSAIO-5.md](ENSAIO-5.md), alternância A/B e intervalo mínimo de 61 s. F01 em 26/12; F02 em 27/12.
- O usuário confirmou Free e disponibilizou arquivo privado exclusivo para a chave de testes. Não se abriu o `.env` indicado no worktree principal. Dispensa inicial do piso de 75% e do teto de 4.000 em F01; após esclarecimento, o usuário pediu todos os testes sem preocupação com cotas. Foram dispensados os blocos e reservas internos, mantendo Free, 48 chamadas, limites do provedor e paradas. [Limites oficiais](https://console.groq.com/docs/rate-limits): 10 RPM, 100 RPD, 8.000 TPM e 200.000 TPD, por organização; cabeçalhos confirmaram RPD e TPM. A chave separada em arquivo não prova cota independente. [Esquema](https://console.groq.com/docs/structured-outputs), [raciocínio](https://console.groq.com/docs/reasoning), [API](https://console.groq.com/docs/api-reference), [cobrança](https://console.groq.com/docs/billing-faqs) e [retenção](https://console.groq.com/docs/your-data): a geração tem limite próprio; saídas estritas não garantem correção semântica. Pode haver retenção excepcional por até 30 dias para confiabilidade e abuso, sujeita aos controles da organização e obrigações legais. Apenas mensagens fictícias.
- Para auditoria local, na raiz, `umask 077` e `export CARGO_NET_OFFLINE=true`. Usar `python3 -B docs/v0.6.0/` seguido de `test_bateria.py -v`, `test_etapa5.py -v`, `resumo_real.py`, `reproduzir_5.py`, `contrastes_5.py` ou `compatibilidade.py`. O último termina com falha na reversão. `externa.py` sem argumento só confere os pedidos iniciais sem credencial ou envio. A rodada externa está encerrada. Não apagar registros, preencher pares ausentes com replay ou reenviar mensagens.

**Avaliação humana pendente:** em ambiente isolado, testar mensagens inéditas com lojas ambíguas, nomes com “Mais”, preço total versus por quilo, compras incompletas e correções compostas; observar se o usuário entende o que foi salvo, consegue corrigir, retomar e cancelar sem repetir fatos. Conferir em separado as respostas de erro, o sentido das perguntas, a legibilidade dos totais e a aprovação de prévias. O teste livre, Telegram e qualquer ativação exigem decisões próprias. Sem acesso ao piloto, dados reais, backups, logs, credenciais Telegram ou instalação em uso. Sem commit, publicação ou deploy.
