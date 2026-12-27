# Etapa 4 · continuidade da conversa · 26/12/2026

**Concluída localmente no [segundo congelamento](#congelamento-2--reexecução-conhecida).** Abertos 128/128; reserva original 27/32 com bloqueadores; após registro, autorização e correções, 32/32 em reexecução conhecida. Sem validação externa ou humana, sem recomendação de ativação.

## Corte anterior à avaliação final

Branch `dev/brasa-v060`, HEAD durante a avaliação `81c8fc5cafeb1406b5e2ff3aaaa892880aeb9e4f`. Árvore do HEAD igual à tag 0.4.0. O **antes** desta etapa inclui todas as modificações locais da [etapa 3](RECUPERACAO.md). A [etapa 2](INTEGRIDADE.md) e os [oráculos, propostas e traços da 1A e 1B](BASELINE.md) continuam presentes. As versões do Cargo.toml e Cargo.lock continuam 0.4.0. Rust/Cargo 1.100.1, SQLite 3.55.0, Python 3.14.10.

**Congelamento 1:** [manifesto de 31 arquivos](CANDIDATA.sha256), SHA-256 `943cff702b952417a1a3269070c1c28a0d4b4dc1fe6a9602e906fb12abde34ba`. Inclui fontes, testes, instrução, esquema, catálogo, fixtures compiladas e manifestos. Binário release local (não executado): `76009f23fa7eceaa34c45e592d4bd46e89fd351df5773cbf464d66dd8d778e68`. Cópia privada `brasa-congelada-28nkxpgj`. Abertura da reserva e testes Python que a importam somente depois da conferência do manifesto. O congelamento identifica os arquivos locais, sem commit.

## Comportamento e decisões

- [Conversa](../../src/conversa.rs): consultar a resposta por conta e ID antes da interpretação. Resolver comandos à parte. Tentar a resposta local numa cópia; se ela não resolver, entregar a mensagem completa aparada nas pontas e os dados anteriores ao único `FnOnce`. Não enviar versão do banco, cálculos, trechos, origens, preferências ou marca de dificuldade. Mantidos o contrato, instrução, modelo, esforço e temperatura. Retry do cliente HTTP explicitamente desligado em `main.rs`.
- [Respostas](../../src/conversa/respostas.rs): após uma dificuldade, guardar só a presença da conta em `dificuldades`. A segunda sem mudança de rascunho traz opções conforme o campo e `/cancelar`. A pendência continua disponível sem aprovação automática. Reentrega, `/ultima` e ajuda não avançam o contador. Progresso, conclusão ou cancelamento limpam a marca. Erros de leitura mantêm o aviso técnico. A marca também cobre `/revisar`. É metadado técnico na mesma transação da resposta; compras, preferências, pergunta e fatos não mudam por erro. A tabela é aditiva, criada se ausente, com `user_version=4`. O rascunho pode ter `efeito` opcional enquanto faltam dados após uma primeira prévia.
- [Entrada](../../src/conversa/entrada.rs): verificar a ressalva de quantidade, a base com o valor já conhecido e o alvo de um complemento de preço. Limitar respostas de nome e substituição de grafia aos nomes ou apelidos reconhecidos por inteiro. Tratar localmente formas completas de grafia com quantidade, quantidade anterior negada ou qualificador. Preservar as barreiras de negação e de registro hipotético e a separação de M13. Formas desconhecidas ou compostas fora da cobertura podem exigir reformulação. A IA não confirma operações.
- **Decisão do usuário:** renovar a prévia quando a espécie só é definida após o primeiro “sim”. O teste `especies_multiplas_e_correcao` agora exige saldo de 23.940 e costela suína ativa após “cordeiro”, nova prévia, novo “sim”, e mantém as verificações de paleta, coração e categoria. Troca, remoção e realocação exibem o efeito e o resumo proposto. Conferir a revisão do grupo antes de continuar e validar o lote na confirmação. Uma troca simples pode ser redirecionada por posição sobre o original, com nova prévia. `👍` só para grafia. `/desfazer` mantém a semântica da 0.4.0, inclusive a escolha de loja ou todas.
- Após paridade básica, avaliados em sequência: [consultas locais](../../src/conversa/consulta.rs) ao último conjunto da própria conta, referências de troca e remoção, [realocação](../../src/conversa/correcao.rs) e edição múltipla. Consulta por total, loja, produto único ou posição na ordem do resumo. Com pendência, indicar “na última compra salva” ou usar `/ultima`. Uma consulta ambígua não escolhe por conta própria.
- **Escopo de realocação decidido pelo usuário:** por exemplo, `mover o sal do Sul para o Norte`. Origem e destino literais, lojas distintas já ativas no grupo, mesma data, produto único na origem, pelo menos um item restante, sem totais declarados por loja. Conferir soma e vínculos. Sem criação de loja, encerramento de origem ou operação de destino dada pelo modelo. Atribuir uma loja ausente no rascunho inicial continua sendo preenchimento de lacuna. Múltiplas alterações usam o conjunto original e a prévia mostra o resultado combinado.

## Ensaios antes e depois, sem reserva

| Controle | Etapa 3 | Congelamento 1 |
|---|---:|---:|
| Testes Rust por modo, 2 externos ignorados | 73 | 98 |
| 25 testes novos e fluxo de espécie revisto sobre cada estado | 2/26 | 26/26 |
| FIN01–20 e bifurcações; CON14 e CON14b | 42/42; 2/2 | 42/42; 2/2 |
| 1A turnos; extrações originais; fluxos principais | 79/82; 31/31; 12/12 | 79/82; 31/31; 12/12 |
| 1B aberta, cenários completos | 128/128 | 128/128 |
| Chamadas simuladas por caminho: 1A; 1B aberta | 75; 156 | 74; 153 |

[Testes de continuidade](../../src/recuperacao/continuidade.rs): a primeira série deu 10 falhas em 11 testes na etapa 3. Na repetição com todos os novos controles e o teste revisto, só `negacao_parcial_so_item_afirmado` e `quantidade_sem_base_conserva_valor_e_recalcula_pergunta` já passavam. Uma falha na primeira rota interrompe aquele teste. Na candidata os fluxos com `ambos` exercitam leitura interna e HTTP em loopback, e o ensaio de restauração usa arquivos SQLite sintéticos privativos. Comandos locais e reentregas falham o teste se chamarem o interpretador.

Exemplos reproduzidos antes: “sal 2 kg por 35” usado como preço do arroz; “eram 2,5 kg” com base injetada concluindo em 20.000 sem autorização da base; “trocar por feijão, eram 3 kg” gravando arroz em 1.500 quando a proposta omitia o produto. Agora as leituras conflitantes preservam os fatos. Na revisão, uma regra de troca bloqueou M17 e fez M18 divergir por consequência. M17 mantém o produto, cita a nova quantidade e nega a anterior. Conferidos os dois valores e preservada a extração histórica sem alterar o JSON. M17 e M18 voltaram a 14.000 e 18.000.

**Comparação por ID:** [1A histórica](MATRIZ.md), [1B histórica](ABERTOS.md) e [traços da candidata, 1A e aberta](candidata.jsonl.gz). SHA-256 do JSONL descompactado `aff60c0d165284589b5de71b5ff544aad0c82179b54a4af4df34aa72e2604239`. 816 registros, inclusive condicionais não executados. H (HTTP simulado), V (validação) e D (domínio) coincidem nas notas da candidata. Na aberta, A 112/128, B e C 120/128 H/V e 122/128 D; todos os IDs abertos passam nas etapas 3 e 4. Na 1A continuam `duvida.1` e `combinado.1` (campo estranho recusado sem mutação) e `escopo.2` (apenas rascunho da escolha aprovada em FIN13, mantendo 23.000). Os F compartilhados e os três caminhos não são amostras independentes.

Entre etapa 3 e congelamento 1, nenhuma diferença nos estados medidos pela sonda nos 82 e 188 turnos. Mudanças de resposta em F12.3, G03.3 e G04.2–3. Reapresentação isolada de pergunta em F12.3, G03.3 e G04.2. Em G04.3, após “não sei” e “não lembro”, a resposta passa a “A pendência continua aberta. Para farofa, mande o valor. Exemplos: ‘30 no total’ ou ‘15 cada’. Se preferir, use /cancelar.” A sonda histórica não cobre a tabela técnica; os testes separados conferem o efeito da marca entre contas, reinício, restauração, reentrega e progresso.

**Segurança e recuperação:** 49/49 no recorte continuidade, financeiros, propriedades, troca com espécie, S04, S02 HTTP e Telegram/Groq simulados. Inclui os cálculos e testes de catálogo da suíte anterior na execução integral, rollback da segunda loja, revisão vencida, privacidade com três contas, HTTP local com esquema estrito e falhas, revisão de lojas, restauração de legado e de rascunho atual. `integrity_check=ok`, `foreign_key_check` vazio no ensaio de restauração. Não houve ensaio de retorno a binário anterior com pendência nova. Preservar binário e backup compatíveis, sem restaurar sobre novas gravações.

## Reprodução

Na raiz do worktree. Usar um diretório privado novo para cada estado. Apenas o cache de registry foi ligado ao Cargo isolado. Sem acesso à configuração de credenciais, aplicativo, testes ignorados ou serviços. Testes debug, release, formatação, Clippy, build e `git diff --check` passaram antes e depois.

```sh
umask 077
export CARGO_NET_OFFLINE=true
export TMPDIR="$(mktemp -d "$HOME/brasa4-comp-XXXXXXXX")"
export CARGO_TARGET_DIR="$TMPDIR/dev" CARGO_HOME="$TMPDIR/cargo"
mkdir "$CARGO_HOME"
ln -s "$HOME/.cargo/registry" "$CARGO_HOME/registry"
git status -sb -uall
git rev-parse HEAD HEAD^{tree} v0.4.0^{tree} v0.5.0^{commit} v0.5.1^{commit}
git worktree list
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo test --release --locked
cargo build --release --locked
cargo test --locked -- continuidade financeiros propriedades s04_restauracao s02_http telegram_e_groq especies_multiplas_e_correcao
python3 -B docs/v0.6.0/comparar_local.py
git diff --check
```

Para o contrafactual, sobrepor **em outra cópia da etapa 3** somente `src/recuperacao.rs`, `src/recuperacao/continuidade.rs` e `src/testes.rs` do congelamento e rodar `cargo test --locked -- continuidade especies_multiplas_e_correcao` em target próprio. Os traços finais abertos foram reavaliados com `avaliar.diagnostico` e `bateria.avaliar_turno`. As pastas intermediárias eram temporárias.

**Avaliação final separada.** [Congelador](congelar.py) e [executor](avaliacao_final.py). O executor verifica o manifesto antes de importar a reserva; fixa o hash e as cotas da 1B. Na primeira rodada, usa `git archive` das três revisões. Instrumenta apenas cópias descartáveis. Não sobrescreve os relatórios locais. Incluir `--anterior CAMINHO` se houver cópia intacta do início da etapa 4. A sequência abaixo descreve o primeiro congelamento, anterior aos ajustes. Para a árvore atual usar a reprodução do segundo congelamento ao fim do relatório.

```sh
python3 -B docs/v0.6.0/congelar.py
sha256sum -c docs/v0.6.0/CANDIDATA.sha256
# Somente na avaliação final, com CONGELADA apontando para a pasta impressa:
python3 -B docs/v0.6.0/test_bateria.py -v
python3 -B docs/v0.6.0/avaliacao_final.py "$CONGELADA"
```

## Reserva · registro anterior a qualquer ajuste

**Congelamento 1 bloqueado.** Primeira avaliação separada, com [matriz por versão e ID](RESERVA.md) e [traços integrais](reserva.jsonl.gz) preservados no worktree. `test_bateria.py -v` 4/4; assinatura da reserva `c7e6d585055b7e7a2b8084254b2a845befa0697dfaa2e106300305285f120c8a`. A pasta `antes` da etapa 3 tinha 29 insumos, manifesto `afedd0613e9c5a47c7ea857a4eafd48366e2e17ed4f4cfbecd971402ee794759`. 32 casos × cinco estados de código × três rotas, 46 turnos e 42 chamadas simuladas por estado e rota, 690 registros. Nenhuma segunda chamada. As rotas não se somam.

| Versão | H/V | D | Primeira divergência em cada cenário que falhou em H/V |
|---|---:|---:|---|
| A 0.4.0 | 26/32 | 26/32 | RI04.1, RM02.1 e RM03.1 (resumo), RE03.2 (3.100 → 9.100 por adição negada), RG01.2, RA02.1 |
| B 0.5.0 e C 0.5.1, cada | 28/32 | 29/32 | RI01.1 (só H/V), RI04.1, RG01.2, RA02.1 |
| Etapa 3 | 28/32 | 28/32 | RI01.1, RI04.1, RG01.2, RA02.1 |
| Etapa 4 congelada | **27/32** | **27/32** | RC01.2, RI01.1, RI04.1, RG01.2, RA02.1 |

1. **RA02.1:** todas as versões registram 500 centavos e respondem “Anotei” apesar de “exclua essa compra antes de registrar”. O oráculo exige zero e estado intacto. Mutação indevida e sucesso falso.
2. **RG01.2:** todas gravam 4.000 ao receber “deu 40” com `base:incerta` para dois sacos. O esperado é perguntar a base. RG01.3 mostra a compra prematura em `/ultima` e RG01.4 não consegue concluir com “no total”. São consequências da mesma falha.
3. **RC01.2:** regressão introduzida nesta etapa. “ficou 24 reais o kg” é recusado com pedido de loja e item, pendência mantida e zero centavos em vez de 4.200. A nova restrição sobre o complemento não reconhece o verbo.
4. **RI01.1:** “seis latas” com unidade proposta `lata` é recusado, zero em vez de 2.700. A passa. **RI04.1:** “cinquentão” não é reconhecido como evidência, zero em vez de 5.000 em todas as versões. Não houve gravação nesses casos.

As notas abertas de 128/128 e reservadas de 27/32 são distintas. Nenhuma delas compensa os bloqueadores. Os casos expostos não constituem amostra inédita para ajustes futuros. Este registro e os traços da primeira rodada devem ser mantidos.

## Após o registro · regressões conhecidas

O usuário autorizou tratar os cinco casos na etapa 4, pedir a base para “deu 40” isolado sem base inequívoca e repetir a avaliação separada depois de novo congelamento. Mantidos o manifesto 1, a matriz e o JSONL da primeira rodada. [Seis testes novos](../../src/recuperacao/pos_reserva.rs), todos com falha antes das correções. Propostas próprias, por HTTP sintético e leitura interna. A suíte Rust não importa o arquivo da reserva.

- **RA02:** bloquear conflito entre compra nova e ordem de exclusão, cancelamento ou desfazer. A matriz de catálogo detectou uma recusa intermediária de “asado de tira”. O substantivo em “de tira” ou “em tira” não é comando. Mantidas as 5.721 variações.
- **RG01:** se a pergunta é de preço e a quantidade difere de uma unidade, “deu” seguido apenas do valor não resolve a base. Guardar o preço, perguntar se é por unidade ou pelo total e manter `/ultima` disponível. Exercitar as duas saídas, 4.000 e 8.000, reentrega, “deu 40 cada”, “deu 40 no total” e “deu 40 o quilo”. A conferência de subtotal em compras completas continua independente.
- **RC01:** reconhecer “ficou” na resposta de preço simples. Manter a conferência de escopo, inclusive outra loja ou produto.
- **RI01:** normalizar lata/latas na quantidade, na embalagem, no conteúdo e no resumo. Conferir também a quantidade por extenso, o número contraditório, a garrafa indevida e três latas de 350 ml.
- **RI04:** admitir “por cinquentão” no fim da expressão com proposta de 5.000 centavos, sem outra quantia. O termo não é uma quantidade. Testes com valor conflitante, sinal, alternativa e expressão composta.

O [diff entre os congelamentos](entre-candidatas.patch.gz) tem SHA-256 descompactado `e025db95d982d9fb30c2819f20bdccc150b7405a5d1923c8d00c32987a9e8a42`. Para reconstruir o primeiro, em **nova cópia privada gravável** somente dos arquivos listados no manifesto 2, aplicar `git apply -R -` recebendo o diff descompactado pela entrada padrão. Conferir `CANDIDATA.sha256` a partir da cópia. Reconstrução testada em `reconstruir-iu35lfze`, manifesto idêntico. Não aplicar no worktree de desenvolvimento.

## Congelamento 2 · reexecução conhecida

[Manifesto de 32 arquivos](CANDIDATA-2.sha256) `ba00f6fec343dbf924c2be43f1fc5bd4c2e069cbe7c6d6e08101781116b84f90`, pasta `brasa-congelada-0yn8sn1z`, binário release local não executado `f74667f93b76cf7f831c3ee6deaf47feb3b7b7637a95897c4e8f53c6127f4d64`. Resultado do worktree sem commit.

| Verificação | Etapa 3 | Congelamento 1 | Congelamento 2 |
|---|---:|---:|---:|
| Suíte Rust em debug e em release, 2 externos ignorados por modo | 73 | 98 | 104 |
| FIN / CON | 42/42 e 2/2 | 42/42 e 2/2 | 42/42 e 2/2 |
| 1A, turnos / originais / fluxos principais | 79/82 · 31/31 · 12/12 | 79/82 · 31/31 · 12/12 | 79/82 · 31/31 · 12/12 |
| Abertos H/V/D | 128/128 | 128/128 | 128/128 |
| Reserva H/V/D | 28/32 | **27/32 na primeira rodada** | **32/32 já conhecidos** |

- Repetidos formatação, Clippy estrito, testes nos dois modos, build release, diff e conferência de novos arquivos. Os seis testes pós-reserva passaram; 55/55 no recorte anterior com `pos_reserva`. A suíte completa inclui 14.784 cálculos, 15.000 entradas da referência racional, variações de preço, 5.721 variações do catálogo e 1.800 reentregas. A comparação final de `brasa-local-egyhe1i1`, reavaliada pelos mesmos oráculos, coincide campo a campo com os 816 registros de `candidata.jsonl.gz`.
- Só depois do segundo congelamento, `test_bateria.py -v` 4/4 e [reexecução separada](REEXECUCAO.md), em `brasa-reexecucao-icbs77ah`. [Traços](reexecucao.jsonl.gz), SHA-256 do JSONL `2cde5bc1b25f436e1e68a94f32ec865b2d58287b6e7501d8a948a99379b5c212`. Mesmas propostas e expectativas nos 138 registros. 41 chamadas simuladas em 46 turnos por caminho; nenhuma segunda chamada. Em HTTP, só mudaram resposta ou estado nestes turnos: RC01.2 → 4.200; RI01.1 → 2.700; RI04.1 → 5.000; RG01.2 → zero e pergunta de base, RG01.3 → zero em `/ultima`, RG01.4 → 4.000 confirmados localmente; RA02.1 → zero, sem lançamento nem sucesso.
- **Limites:** sem bloqueador financeiro observado na candidata final nos testes executados. Os dois bloqueadores da primeira avaliação foram reproduzidos e corrigidos. Não resta reserva inédita nesta bateria. Os resultados não estimam a taxa externa. As três diferenças históricas da 1A permanecem visíveis. O vocabulário local de preço, grafia e comandos é restrito; menções de intenção e escopo dependem de formas textuais testadas. Transferências que criem destino, esvaziem origem ou envolvam totais por loja ficaram fora do escopo. Não houve acesso ao piloto, credenciais, dados reais ou serviços externos, teste ignorado, commit, publicação ou deploy.

Para repetir o segundo congelamento com o ambiente offline descrito acima, depois dos comandos comuns de verificação e da comparação aberta:

```sh
cargo test --locked -- pos_reserva continuidade financeiros propriedades s04_restauracao s02_http telegram_e_groq especies_multiplas_e_correcao
sha256sum -c docs/v0.6.0/CANDIDATA-2.sha256
python3 -B docs/v0.6.0/congelar.py
# Indicar em CONGELADA a nova pasta impressa. Somente na avaliação separada:
python3 -B docs/v0.6.0/test_bateria.py -v
python3 -B docs/v0.6.0/avaliacao_final.py "$CONGELADA" --reexecucao
```
