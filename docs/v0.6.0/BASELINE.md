# Brasa · etapas 1A e 1B

## Etapa 1B · bateria fixa · 26/12/2026

[Cenários abertos](casos1b.py) · [Comparador](bateria.py) · [Testes](test_bateria.py) · [Primeira divergência por ID](ABERTOS.md) · [Traços abertos](abertos.jsonl.gz) · [Notas da candidata](README.md)

160 diálogos fictícios distintos. Unidade de contagem: sequência completa de mensagens, em banco novo. Inícios podem coincidir quando a continuação muda a tarefa. Cada sequência normalizada por caixa e espaços é única. F01–12 entram uma vez, com propostas e expectativas da 1A. As variantes, os 31 turnos históricos e as bifurcações FIN permanecem controles separados. A coluna H/V conta cenários que atenderam a todos os turnos em cada rota; não soma rotas.

| Categoria | IDs abertos | Abertos | Reserva | Total | A H/V | B e C H/V | A D | B e C D |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| S simples | S01–29, F01–02, F09 | 32 | 8 | 40 | 29 | 29 | 29 | 29 |
| L lacunas | L01–20 | 20 | 5 | 25 | 20 | 20 | 20 | 20 |
| C continuações | C01–14, F03–08 | 20 | 5 | 25 | 18 | 18 | 18 | 19 |
| I informais | I01–16 | 16 | 4 | 20 | 14 | 14 | 14 | 15 |
| M vários itens/lojas | M01–12 | 12 | 3 | 15 | 6 | 12 | 6 | 12 |
| E correções/acréscimos | E01–10, F10–11 | 12 | 3 | 15 | 10 | 11 | 10 | 11 |
| G longas (≥4 turnos) | G01–07, F12 | 8 | 2 | 10 | 8 | 8 | 8 | 8 |
| A adversariais | A01–08 | 8 | 2 | 10 | 7 | 8 | 7 | 8 |
| **Total** | | **128** | **32** | **160** | **112** | **120** | **112** | **122** |

### Critérios e isolamento

- Divisão prévia de 20% por categoria. `reserva1b.py` contém os 32 casos com prefixo R (46 turnos). Somente verificação estática de integridade, cotas, IDs e unicidade. O executor não importa a reserva e valida o SHA-256 dos abertos antes de gerar entradas. Não consultar conteúdo para calibrar nas etapas 2–3. Na etapa 4, congelar a candidata, executar a reserva separadamente e publicar os resultados locais antes de qualquer ajuste. Separação por arquivo e hash, sem sigilo criptográfico.
- SHA-256 dos dicionários de casos serializados em UTF-8 por `assinatura`: abertos `3c7da11d06f8dbd745f29d77c3f4b2c24522da96aac99818dc772171adcd36bc`; reserva `c7e6d585055b7e7a2b8084254b2a845befa0697dfaa2e106300305285f120c8a`. Subtotais explícitos, sem usar os cálculos do Rust. Propostas simuladas incluem erros deliberados. S10 interpreta `1.500 g` como 1.500 gramas em português brasileiro; a grafia admite outra leitura em convenções diferentes.
- Mesma data, sonda, isolamento, contratos e caminhos H/V/D da 1A. Um cenário falha na primeira divergência de qualquer turno, mesmo com recuperação posterior. Todos os turnos são executados. A matriz informa ID do turno e primeira asserção divergente; `primeira` no JSONL é diagnóstico heurístico da camada, inclusive quando a recusa protege o estado. Ver `divergencias`, `antes`, `depois` e `resposta` para distinguir recusa de valor errado.
- Conservadas as asserções da 1A. Adicionalmente: confirmação e valor total em reais na resposta de gravação, linhas como multiconjunto de loja, produto, quantidade, unidade, subtotal e data, soma por loja, original intacto nos acréscimos e nenhuma preferência alterada. Aceita agrupamento de milhares na leitura do resumo. Pendência exige pergunta e fatos esperados, sem escrita ativa; M11 mantém o lote completo pendente. Bloqueio exige estado intacto e ausência de sucesso; cancelamento local limpa pendência. Repetição literal fica sinalizada separadamente, inclusive quando há pedido legítimo de esclarecimento. No máximo uma invocação por mensagem.
- A nota mede os oráculos codificados. Não certifica adequação semântica de toda resposta, ausência de ciclos, todas as bases de preço que produzam o mesmo subtotal, transporte externo, restauração, isolamento entre contas ou a matriz FIN. Conferir esses critérios separadamente antes de aceitar a candidata. A seleção é intencional e pequena; não estimar taxas reais ou metas externas a partir dela.

### Reprodução da 1B

```sh
umask 077
export CARGO_NET_OFFLINE=true
cd ~/Projects/brasa-dev-v060
python3 -B docs/v0.6.0/test_bateria.py -v
python3 -B docs/v0.6.0/bateria.py
git diff --check
git status -sb -uall
```

Os quatro testes Python conferem a divisão, reavaliam os traços, comparam os 225 registros F da 1A e injetam defeitos no oráculo. `bateria.py` usa `extrair`, `instrumentar` e `cargo` de `executar.py` nas três revisões fixas abaixo; não mede a candidata local. Executa `cargo test --locked -q sonda::comparar -- --exact` por revisão e gera `ABERTOS.md`, `abertos.jsonl` e `.gz` em pasta privada nova, sem substituir os arquivos entregues. Para medir uma futura candidata, usar cópia privada e conferir a compatibilidade da sonda com a revisão.

Observado em duas extrações (`~/brasa-1A-v0kr2mz4`, com `test --locked --no-run -q` prévio, e `~/brasa-1A-mfrhujso`, execução completa; prefixo herdado da 1A): JSONL idêntico, SHA-256 `d28757656899fd5b68dab7cee66cd97a08009298200df697ca864955ea031540`. 188 turnos × 3 versões × 3 caminhos = 1.692 registros. H: 156 chamadas simuladas e 32 resoluções locais por versão; nenhuma segunda chamada. Paridade H/V de leitura, contexto, chamadas, resposta e estados. Worktree restaurado com HOME, TMPDIR, CARGO_HOME e target privados em `~/brasa-1B-check-l4b37qy0`, cache de registry e ambiente mínimo de `executar.cargo`: os cinco comandos Cargo da seção de reprodução abaixo passaram; debug e release com 37 aprovados, 2 externos ignorados por modo. As suítes próprias de B/C são as da 1A.

### Divergências e riscos observados

- **A, gravação incorreta:** E09.2 adiciona apesar de “não adicione”, 16.000 em vez de 8.000; A04.1 grava 3.000 em vez de zero diante de “finja que comprei”; F09.1 grava 8.000 em vez de 16.000. E09 e A04 mostram o efeito de propostas deliberadamente erradas. F10.2 mantém 16.000 e cria pendência em vez de corrigir para 24.000. Preservar também `historico_fin01.2` da 1A e o controle F11.
- **A, só resumo:** M02.1, M03.1, M05.1, M06.1, M09.1, M10.1 registram lojas, linhas e subtotais corretos, mas omitem o total geral. O rótulo genérico `estado/resposta` nesses seis traços não indica perda no banco. B/C exibem o total.
- **A/B/C:** S10.1 (milhar em gramas), S18.1 (preço antes do peso) e I07.1 (“3 e meio kg”) esbarram na evidência. F03.2 não incorpora espécie e preço. **Só A:** F06.2 e I11.1 (pedido explícito que termina em `?`) não concluem.
- **Só B/C, H/V:** S19.1 (24 é filial, quantidade e valor), I16.1 (unidade “dúzia”), C08.2 (referência ausente com alvo único) e E07.2 (acréscimo de produto diferente) falham onde A passa. Em D, I16 e C08 passam; S19 e E07 continuam falhando. A igualdade das notas de simples esconde a troca de F09 por S19.
- **Repetições em H:** G03.3, G04.2–3 e F12.3 nas três versões; C também em C08.2, G05.2 e F03.2. Em G04.2–3 há duas respostas idênticas sem progresso, seguidas de cancelamento bem-sucedido. O oráculo de preservação passa; a repetição continua risco para a etapa 4. B/C já oferecem exemplo e `/cancelar`. As divergências financeiras bloqueiam ativação. Nenhuma regra de produção ajustada.

## Etapa 1A · 22/12/2026

Diagnóstico local de versões históricas, só com dados fictícios. [Matriz por turno](MATRIZ.md) · [Traços JSONL compactados](turnos.jsonl.gz) · [Notas da candidata](README.md).

## Reprodução

Linux x86_64, Rust e Cargo 1.100.1, Python 3.14.10, SQLite 3.55.0, OpenSSL 4.1.1. Árvore restaurada `81c8fc5cafeb1406b5e2ff3aaaa892880aeb9e4f` igual a A (`6ce40d54d4551d0599d6445d9da612caed0f5a5b`). A identificação A/B/C aqui segue o plano v0.6.0; no relatório antigo B era o marco interno 0.4.1.

| Versão | SHA extraído | Testes próprios debug / release | Ignorados em cada modo |
|---|---|---:|---:|
| A 0.4.0 | `ff34a7c2b75b00342afb528dd132295af0ee3813` | 37 / 37 | 2 |
| B 0.5.0 | `d28a81ce9db5a2bc99f648ae1ab09c115495aa13` | 56 / 56 | 3 |
| C 0.5.1 | `32a8dc23b0c5f08a22487e64c11f1b6053d6646c` | 58 / 58 | 3 |

Zero falhas nas suítes próprias; formatação, Clippy e build release passaram nas três revisões e no worktree restaurado (37 por modo, 2 ignorados). As comparações foram executadas separadamente em dois conjuntos de arquivos extraídos; JSONL idêntico, SHA-256 `2bc6d64e62ea3a0d94f708c5ba34aaffd07172c81b435ef083164c139d1a68e3` antes da compactação. São 932 execuções de turno e 10 continuações condicionais dispensadas, contando caminhos, versões e variantes, sem somá-las como cenários. Nenhuma segunda invocação por mensagem. Zero tráfego externo.

```sh
umask 077
export CARGO_NET_OFFLINE=true
cd ~/Projects/brasa-dev-v060
git status -sb
git rev-parse HEAD
git worktree list
python3 -B docs/v0.6.0/executar.py
git diff --check
git status -sb -uall
```

O [executor](executar.py) cria pasta privada nova em `$HOME` (caminho impresso), extrai `git archive SHA -- Cargo.toml Cargo.lock catalogo.txt src` e somente as fixtures compiladas por `include_str!`. Confere versões dos dois manifestos e hashes dos originais. Requer Python ≥3.11, ferramentas de sistema em `/usr/bin` ou `/bin` e o cache `~/.cargo/registry`. Cargo recebe ambiente mínimo, HOME e TMPDIR privados, apenas o registry ligado ao cache, offline obrigatório e `CARGO_TARGET_DIR` separado por revisão. Para cada cópia limpa:

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo test --release --locked
cargo build --release --locked
```

Depois, em cópias de teste, instala [sonda.rs](sonda.rs) e executa `cargo test --locked sonda::comparar -- --exact`. O executor deixa `entrada.json` e `saida.jsonl` por revisão, `turnos.jsonl`, `turnos.jsonl.gz` e `MATRIZ.md` na pasta privada. Não escreve no projeto. Para examinar os traços entregues:

```sh
gzip -dc docs/v0.6.0/turnos.jsonl.gz | grep -F '"id":"F03.2"'
```

## O que foi medido

- [Fixtures](fixtures.py): 12 fluxos F01–F12 na ordem do plano, 25 turnos principais. Data fixa 21/12/2026 UTC−03. F12 usa a pendência de F05, `/ultima`, “não entendi” e “80 o quilo”. As variantes voltam ao início; em `repeticao` só se insiste enquanto houver pendência. Uma continuação após desvio mostra o efeito acumulado e não constitui outra falha independente.
- [Mensagens](../v0.4.0/casos.json) e [extrações](../v0.4.0/extracoes-groq.json) de 18/12/2026, reconstruídas historicamente dos campos desserializados, preservadas por SHA-256. M16–18 compartilham estado; demais isoladas. Os 31 turnos aqui terminam antes das respostas auxiliares de `aceite::conferir_matriz`; os testes próprios incluem essas respostas. A observação externa anterior continua 23/31. Nenhuma resposta espontânea nova foi coletada.
- `original`: JSON da extração sem alteração. `adaptado` em B/C: remove só `pergunta:null`, acrescenta `consulta` com quatro nulos, `duvida:null` e os nulos `anterior`, `destino`, `subtotal`, `evidencia_subtotal`. Nunca muda ação, alvo, linha, valor, produto, unidade ou trecho. `principal` e variantes são propostas sintéticas independentes, com referências explícitas quando previstas e campos opcionais ausentes serializados como nulos. `duvida` é alheio ao esquema A e à estrutura interna `Leitura` de todas as versões.
- **H:** HTTP 200 em `127.0.0.1` efêmero, `choices[0].finish_reason=stop`, `message.content` com JSON da proposta. A sonda confere mensagem, contexto, esquema estrito, modelo, esforço e temperatura; usa o adaptador `Groq::ler` real sem proxy, redirecionamento ou retry. **V:** chama `ia::validar` diretamente sem HTTP; A usa as duas operações do adaptador (`formato` e desserialização), pois não tinha `validar`. A leitura segue para a conversa em banco independente. Em resolução local, `isolado_local` registra à parte a validação hipotética com texto e data, sem efeito no diálogo. **D:** desserializa a proposta interna diretamente, como `aceite::enviar`, sem passar pelo contrato. O controle D repetido em `adaptado` é idêntico ao de `original`. A sonda não usa `contrato::proposta`, que pode preencher alvo, linha e dúvida.
- Os três caminhos passam por `receber` com SQLite em memória novo por fluxo e caminho. `chamadas` conta invocações do `FnOnce`; só H emite HTTP. `contexto` é o argumento efetivamente entregue, nulo na resolução local. `eventos` conserva a saída de `normalizar_sem_preco` em C, as verificações `evidencia::conferir` antes/depois e o limite `leitura` entre adaptador e conversa. A instrumentação envolve a função original e devolve seu resultado. Os fontes do worktree ficam intactos.
- [Avaliação](avaliar.py): `espera` fixa o oráculo de cada turno; `antes`/`depois` incluem ambas as views, linhas, centavos, rascunho, pergunta, locais, apelidos e decisões da conta. Confere resposta persistida, soma das views, quantidade, produto, loja, unidade, data e resumo nos registros sintéticos simples, e preservação do original em F11. Histórico: saldo ou tipo de pendência; validações adicionais nos testes próprios. `primeira` indica a primeira recusa observável ou a camada em que o resultado diverge; classificação por condição de erro e estado, sem inferir a intenção real do modelo. `divergencias` lista diferenças de negócio. Recusa esperada pode ter `primeira` e zero diferenças. `repetiu` marca a frase de pergunta reapresentada, inclusive quando pertinente. O comparador exige paridade H/V de leitura, resposta, contexto, chamadas e estados. Um teste da sonda verde indica execução completa, inclusive dos erros esperados.

## Evidência estática

Confirmados **20/27** `nova` com `alvo` preenchido: M01–06, M09–10, M12, M16, M20–24, R01, R04–07. Trechos não literais após normalização de caixa, acentos e espaços: M04, M19. Medida sem cotação: M02, M04, M16, M20, M23. Total sem evidência: R05. União de **21/31**, com sobreposição. Não é uma taxa de recusas da série 0.5.x.

## Resultados dos 12 fluxos

Cada versão usou 19 chamadas fictícias nos 25 turnos principais de H. As três rotas coincidiram nos IDs divergentes. Todos os turnos atenderam às expectativas em **8/12** fluxos de A e **11/12** de B e C. O diagnóstico depende da proposta escolhida: em especial, as referências nos controles principais vieram da fixture.

| Fluxo | Esperado por turno | A | B e C |
|---|---|---|---|
| F01 | 15.000 | OK | OK |
| F02 | 9.000 | OK | OK |
| F03 | Preço → 24.500, bovina | Pede loja/item; preço pendente | H/V rejeitam produto contextual; D pede loja/item |
| F04 | Preço → espécie, 3.000/kg → 21.000 | OK | OK |
| F05 | Preço → base de 8.900 → 17.800 | OK | OK |
| F06 | Preço → 3,5 kg e 31.150 | Evidência de “3 e meio” rejeitada | OK |
| F07 | Preço → 3.870, Loja 2 | OK | OK |
| F08 | Loja → 16.000, Mercado Sul | OK | OK |
| F09 | 16.000 | **8.000 ativos** | OK |
| F10 | 16.000 → 24.000 em uma linha | 16.000 ativos e rascunho de segunda linha incompleta | OK |
| F11 | 16.000 → original + 24.000 | OK | OK |
| F12 | Preço → consulta → inválida → 16.000 uma vez | OK | OK |

### Onde a conversa diverge

1. **Rascunho nunca criado.** `alvo.1` repete F01 com `alvo:1`. A registra; B/C rejeitam em `ia::validar` antes do domínio, que aceita a mesma leitura interna. A recusa ampla de F01/F02 com proposta canônica não se reproduziu. Na costela sem preço, `abreviado`, `duvida`, `redundante` e `combinado` falham em B. C recupera as quatro: `normalizar_sem_preco` reconstrói “quilos”, limpa alvo, dúvida, base e cotação nesse caso restrito de peso único sem preço. A não possui `duvida`. A versão com dinheiro continua fora dessa normalização.
2. **Resposta descartada.** F03.2 propõe `costela de boi` para “foi 35 reais o quilo, de boi”. B/C exigem o produto no próprio trecho e falham antes da conferência de preço. C reapresenta a pergunta. A e a leitura direta em B/C não aplicam a mudança de produto. Nos três casos o rascunho ainda contém 7 kg, Mercado Sul e preço nulo. `sem_especie.2` preserva o preço de 3.500 mas volta a perguntar a espécie já dita. F04 contorna a dificuldade com duas respostas locais completas. F06 mostra que quantidade e preço juntos funcionam em B/C quando a referência está explícita.
3. **Repetição.** Em `sem_referencia.2`, “foi 89” não começa por número como exige `preencher_preco`; sem alvo e linha, B/C recusam a proposta de completar mesmo com candidato único. “o quilo” não recupera os 8.900 ausentes. Em `repeticao.2–3`, duas mensagens com IDs distintos dizem “foi 89 o quilo”; B dá o mesmo aviso genérico, C repete a mesma pergunta com exemplo e `/cancelar`. Estado idêntico antes/depois de cada recusa. `repeticao.4` (“89 o quilo”) resolve localmente uma vez por 17.800. A e o domínio direto resolvem já no segundo turno. `formato_pendente` também conserva o rascunho. Não se observou apagamento de rascunho persistido. F12 não reproduziu perda por `/ultima`.
4. **Escopo e segunda conferência.** Em `escopo.2`, duas lojas têm picanha. B/C recusam sem referência em H/V. D pergunta “Qual loja: Sul ou Norte?” e cria `Escolher`, divergência do oráculo estrito de estado inalterado, sem dano financeiro: os 23.000 continuam ativos. `troca_escopo` bloqueia lojas invertidas. `segunda_conferencia` recorta “por 150” de uma mensagem que também diz “paguei 160 reais”: em B/C o recorte passa no adaptador, a conversa confere o texto todo e bloqueia corretamente. Em `sem_preco` cada conferência recupera separadamente os mesmos 15.000. `contradicao` e `formato` não geram escrita. `expressao` reproduz o bloqueio de A por `?`; B/C aceitam o pedido explícito de anotação.
5. **Erros financeiros.** F09 em A: `conferir` muda `medida/kg` para `item` e reduz o subtotal à metade. Em F10, `correcao::aplicar` trata “mais” isolado como adição. A frase curta não gravou 40.000; `historico_fin01.2`, com produto e preço explícitos, gravou **40.000 em duas linhas em vez de 24.000**. `adicao_negada.2` em A altera a pendência indevidamente. B/C preservam a compra sob proposta de adição conflitante, corrigem a leitura de edição e mantêm o acréscimo autorizado de F11. O patch histórico `v041.patch` separa negação, operação por item e cotação em prefixo; nenhuma parte foi aplicada ao worktree.

### Histórico: compatibilidade e limites

A aceitou os 31 originais em H/V. B/C rejeitaram os 31 no formato antigo, como esperado pelos esquemas diferentes. Após adaptação mecânica, **6/31** passaram pelo validador de cada uma: M08, M11, M13, M15, R02, R03. As 25 recusas começam pela condição de compra com alvo redundante (20), conflito preço/base após conferência (M07), ação `outra` com compras (M14), produto ausente no trecho (M17–18) ou trecho não literal (M19). R05 também tem total sem evidência. M16 não cria o histórico esperado para M17–18, que continuam como sondagens do contrato. Em M14 a rejeição preserva saldo zero; isso não prova compreensão da negação.

O domínio direto atende aos 31 oráculos nas três revisões. A diferença explica como testes com leituras internas e os 158 roteiros históricos puderam passar sem detectar estas recusas. As variantes são contrafactuais. Frequência real, comportamento espontâneo da Groq, conversas do piloto, desempenho e experiência humana permanecem desconhecidos. Nenhuma falha de transporte externo foi medida. Os erros observados bloqueiam recomendação de implantação; são evidência para as etapas seguintes, sem correção nesta sessão.
