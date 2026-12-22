# Brasa · verificação e ativação da v0.5.0

**Ativação autorizada em 22/12/2026.** A v0.5.0 inclui o marco interno v0.4.1. A suíte local passou em debug e release (56 testes por execução; três externos ignorados), assim como formatação, Clippy e compilação de produção. A restauração foi aberta duas vezes em ambiente isolado. O backup final e o banco após a atualização passaram nos testes de integridade e referências, com conteúdo idêntico nas 15 tabelas e views. O serviço iniciou em instância única e confirmou conexão ao Telegram.

**Limite da verificação:** a conexão não comprova uma conversa completa. Não houve nova avaliação com a Groq nem medição de ponta a ponta. Os resultados comparativos abaixo são do ensaio local de 21/12/2026, com dados fictícios.

[Critérios](ACEITE.md) · [Matriz por ID](MATRIZ.md) · [Casos](casos.json) · [Contrato e transições](CONTRATO.md) · [Marco financeiro](v041.patch) · [Executor](validar.py)

## O que mudou nos mesmos textos

Na base, FIN01 gravou 2 + 3 kg, R$ 400. A correção agora deixa uma linha de 3 kg, R$ 240. Injetar `adicionar` contra “não mais 2” conserva R$ 160 e pede decisão. FIN02 continua somando um acréscimo explícito: R$ 400. FIN04 com “preço por kg 80 reais” passou de R$ 80 para R$ 160. FIN05 aceita cotação e subtotal juntos. FIN06 com R$ 150 mostra a diferença de R$ 10 e aceita corrigir o total para R$ 160 ou a cotação para R$ 75/kg. Nenhuma compra ativa durante a divergência.

No desenvolvimento, CON14b induziu lançamento de R$ 10 e FIN13b inverteu lojas mantendo a soma correta. As duas candidatas foram corrigidas e reexecutadas: bloqueiam as propostas. FIN09b protege contra usar o “10” de um saco como preço. FIN17b deixa intacto o original durante uma correção com acréscimo incompleto. Nenhum erro financeiro ou de isolamento observado nas verificações finais das candidatas. A cobertura não esgota as combinações possíveis de português e JSON.

| Medida local | A · 0.4.0 | B · 0.4.1 | C · 0.5.0 |
|---|---:|---:|---:|
| Testes Rust próprios, debug e release, por execução | 37 | 41 | 56 |
| Ignorados externos, por execução | 2 | 2 | 3 |
| FIN01–20 com bifurcações, de 42 | 21 | 42 | 42 |
| Conversas A–K, de 100 | 72 | 80 | 100 |
| Reserva incluída, de 20 | 17 | 18 | 20 |
| Conjunto ampliado, de 158 roteiros | 101 | 132 | 158 |
| Turnos percorridos / 368 | 316 | 321 | 368 |
| Chamadas simuladas nesses turnos | 253 | 254 | 272 |
| Turnos A–K / 265 | 220 | 222 | 265 |
| Chamadas simuladas em A–K | 166 | 167 | 184 |
| Compras claras diretas corretas / 73 turnos previstos | 69 | 71 | 73 |
| Primeira conclusão correta / 84 cenários com conclusão prevista | 77 | 80 | 84 |
| Turnos até essa conclusão (média condicional) | 1,23 | 1,24 | 1,27 |
| Contexto da última compra, 1 / 6 / 12 itens, bytes UTF-8 | 162 / 582 / 1092 | mesmo código de A | 151 / 571 / 1081 |
| Executável release, bytes | 2.583.520 | 2.627.584 | 2.735.440 |
| 600 operações locais release, p50 / p95 (µs) | 189 / 322 | 231 / 352 | 189 / 1.039 |

As suítes próprias passaram em debug e release, incluindo formatação, Clippy com avisos fatais e build release. A matriz ampliada é outra execução: é esperado que o teste comparativo de A e B termine com falhas. NS denota contrato ou função ausente. As funções novas de C não entram no aceite financeiro de B. A [matriz](MATRIZ.md) identifica turno e saldo na primeira divergência de cada roteiro. Cada caso recomeça em banco fictício vazio; alguns têm preparação explícita, como a compra de R$ 50 de D02. Comparam-se interpretações internas injetadas; o mesmo texto chega inteiro ao interpretador, aparando espaços das pontas. O comparativo não chama o modelo.

**Denominadores.** Não se executam turnos posteriores a uma divergência. A e B alcançaram 72 dos 73 turnos diretos previstos. Para a primeira conclusão, consideramos cenários A–K cuja primeira proposta `nova` deve levar a uma compra: dos 91 com essa proposta, sete preveem bloqueio ou desistência (B06, B10, E08, F09, I04, K01 e K04). Até o primeiro “Anotei” com estado correto: A 62/12/3, B 64/13/3, C 65/15/4 em um/dois/três turnos, respectivamente. Uma falha posterior não apaga a conclusão inicial. As amostras de concluídos diferem; a média não demonstra redução de atrito. Em C, os 73 pedidos claros aferidos salvaram diretamente. Reformulações espontâneas e desistências reais não foram medidas.

**Desempenho.** Cronômetro da regressão `reentregas_1800`, SQLite em memória e interpretação simulada, sem tempo de entrega. A reprodução com `validar.py` gerou matriz idêntica e mediu A 138/225, B 248/501 e C 282/336 µs (p50/p95), antes da última verificação de mensagens editadas. A variação entre rodadas não sustenta uma conclusão de ganho de velocidade. O contexto foi medido com sal, mesma loja e referências “aquele”, “lá”, “o segundo” e “mesmo preço”. Remover o recorte eliminaria os candidatos; manteve-se a lista inteira. Não houve experimento de compreensão sem contexto. Tamanho em bytes não estima tokens.

## Cobertura, interpretação e limites

- A10, B10, C15, D15, E10, F10, G10, H5, I5, J5, K5: 100 roteiros com 265 mensagens incluindo preparações. D: cinco de 5–6, cinco de 8 e cinco de 10. Há 20 marcados `reserva`, três longos. Expectativas fixadas antes dos ajustes contextuais; reserva interna, sem cegamento independente. As execuções adicionais, reentregas e mutações não entram nessa contagem. Os outros 58 roteiros incluem 42 financeiros, desdobramentos CON e repetição após desfazer.
- `roteiros` percorre `receber` → SQLite. A cada turno verifica saldo das duas views, estado pendente, chamadas e conteúdo da resposta por ID. Compara tabelas de domínio nas consultas, durante pendência e após reentrega numa conexão restaurada via backup. Há asserções específicas de linha, quantidade, preço, base, conteúdo, loja e data em `verificar`. A cobertura de campos é seletiva: o instantâneo completo está disponível no traço, sem oráculo independente para cada coluna de todos os turnos. A restauração em memória testa troca de conexão. Testes em arquivo verificam abertura e WAL separadamente.
- `conversas_com_esquema` repete A–K preenchendo nulos obrigatórios e referências da fixture pelo adaptador de teste. `quatro_propostas` usa os 30 marcados `risco` × correta, quantidade omitida, base contraditória e trecho inventado. As 120 execuções passam pelo validador de transporte e domínio. Omissões recuperadas pela medida literal. Contradições e invenções sem lançamento, rascunho ou aprendizado. As mutações não cobrem toda a diversidade de erros do modelo.
- `referencia_racional`: 15.000 combinações adicionais, k=1…15.000, resto inteiro para conferir arredondamento e conversões. `variacoes`: 320 formas, incluindo sinais, decimais, erros, extenso e distintas posições da cotação. `ordem_e_vinculo`, `trocas_de_escopo`, `ambiguidade_sem_edicao`, `fronteiras_de_data`, `mudanca_de_revisao_invalida_confirmacao` cobrem alvo, ordem, data e confirmação vencida.
- [Regressões anteriores](../v0.4.0/RESULTADOS.md): M01–24, R01–07, reprodução de 31 extrações fictícias, matriz de 14.784 cálculos, 5.721 variações de catálogo e 1.800 reentregas. Mantidos os originais; o servidor fictício de sucesso em `testes.rs` foi adaptado ao novo formato HTTP. `contas_e_contexto` intercala três contas com preferências e respostas diferentes. `telegram_e_groq_http_simulados` inclui remetente bloqueado, grupo, mídia e envio com falha após commit. `telegram_canal_edicao_e_identidade` verifica canal, grupo, edição e identidade divergente sem criação de estado. Não houve ensaio de polling real.
- `falhas_http`, `timeout_http`, `s02_http_sem_mutacao`: servidor de loopback, esquema enviado, campos extras/ausentes, precisão, inteiros, tipos, nulos, enum, data, tamanho, excesso de itens, recusa, resposta truncada, 401, 429, 503, redirecionamento, conexão fechada e timeout. Sem credencial real. `m25_m26_s01_s02` induz erro na segunda loja e verifica rollback. `s04_restauracao_migracao_reinicio` usa o legado sintético 0.3.1 e interrupção por trigger. `estado_v040_e_futuro` usa o formato compatível v4, com dados gerados localmente; `futuro_e_wal` restaura backup online com WAL, duas aberturas, integridade `ok`, nenhuma violação de FK e rejeição de versão futura. Não houve teste com arquivo do piloto, falha física ou corte de energia.
- As respostas são locais. Em D01 a pergunta passa só ao carvão; em D02 a consulta mantém o rascunho; em D03 recusar a troca conserva o carvão. A orientação de retomada inclui exemplos e `/cancelar`. O tom e a naturalidade ainda precisam de avaliação humana. Referências vagas, negações fora das formas cobertas, lojas abreviadas e evidências parciais podem exigir reformulação. O filtro de intenção não comprova por si só a intenção do usuário.

## Reprodução e segurança

Linux x86_64, Rust 1.100.1, SQLite 3.55.0, Cargo offline com lockfile. Base `ff34a7c2b75b00342afb528dd132295af0ee3813`. B aplica [v041.patch](v041.patch) à base; C usa os fontes locais. Sem dependência nova na aplicação. Geração determinística, sem RNG; data nova 21/12/2026 UTC−03, salvo viradas explícitas; M/R mantêm 18/12. Versão do esquema de proposta e instruções 0.5.0, SHA-256 de `src/ia.rs` `d077c4be17bfb7994f619066224af9139fde41a86a978656553a01bd90a7b69d` e `src/instrucao.txt` `2886f4525e60649f5d5de35653a02e8e1565d7415f91205d48117cb35c7c2bc5`.

```sh
umask 077
python3 docs/v0.5.0/validar.py
git diff --check
```

O executor imprime o diretório privado e guarda `040.log`, `041.log`, `050.log` e `MATRIZ.md`. Dentro de cada cópia, com `CARGO_NET_OFFLINE=true` e `CARGO_TARGET_DIR` exclusivo, são executados `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, `cargo test --release --locked`, `cargo build --release --locked` e a amostra de latência. O teste comparativo posterior substitui as fixtures de B pela matriz completa e adiciona o executor de B em A. Recrie a cópia para repetir a suíte própria. Os logs de `BRASA_TRACO=1` destinam-se apenas a fixtures fictícias: relacionar `caso` e `turno` com `casos.json` para proposta, estado anterior e expectativa. Não registrar dados do cliente. A assinatura de duplicidade não é criptografia. Não foi adicionada memória de chat.

## Pendente de autorização

Simulação de orçamento **sem rede**, na cópia C: `BRASA_CASO=D01 cargo test --locked ensaio_sem_rede -- --nocapture` → 6 chamadas previstas para 8 turnos; teto de uma por turno. `externa_por_caso` é ignorado e exige caso, autorização explícita por ID, teto de chamadas, intervalo e chave. Antes de qualquer uso, confirmar organização Free, retenção, limites de requisições e tokens, reserva do piloto, teto autorizado e monitoramento de tokens. O limite automático é de chamadas; a suíte por si só não garante o orçamento de tokens. Não executar se a reserva não puder ser assegurada. Parar em falha, divergência, 429, autenticação ou risco ao piloto. Nunca usar `--ignored` em bloco.

Nenhuma medição nova de tokens, precisão do modelo, p50/p95/máximo de IA, Telegram ou aparelho. As metas de 95%, 2.000 tokens/chamada e p95 de 2 s não foram avaliadas. O histórico externo de 23/31, 44.281 tokens e p50/p95 de 835/1.162 ms não é uma medição de conversas longas. A reprodução local de 31 casos não altera aquele resultado. Comparação externa pareada A/B/C, avaliação humana e teste Telegram separado continuam pendentes. Em caso de [reversão](../v0.4.0/RESULTADOS.md#ativação-e-recuperação), não restaurar sobre gravações novas sem reconciliação.
