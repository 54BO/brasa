# Etapa 5 · ensaio sem rede · 26/12/2026

**Preparação local concluída. Autorização e consumo externos nesta sessão: 0 chamadas, 0 tokens, R$ 0.** Validação externa e humana pendente. O [conferidor](ensaio_sem_rede.py) lê somente dois artefatos sintéticos locais; não envia mensagens, nem mesmo em loopback. Não existe modo de envio neste ensaio.

## F01 · primeiro par isolado

**Decisão mais recente, exclusiva para F01:** o usuário autorizou preparar e verificar o teste local com resposta fictícia. Para eventual execução externa desse par, dispensou o piso de 75% e o teto de 4.000 tokens por chamada, aceitando possível consumo da cota compartilhada. O teto para esse futuro teste é **duas tentativas no total**, uma na 0.4.0 e uma na candidata 2, sem repetição. A decisão não autoriza credenciais, envios ou acesso ao piloto.

O restante deste documento registra o planejamento original dos 12 pares. Os totais de tokens e as garantias de reserva desse planejamento não se aplicam ao F01 isolado. F02–F12 continuam fora da autorização. Não iniciar o bloco 1 nem repetir F01 em outra rodada automaticamente.

### Procedimento local

Na raiz do worktree de desenvolvimento, com o cache de compilação local:

```sh
umask 077
export CARGO_NET_OFFLINE=true
python3 -B docs/v0.6.0/f01_local.py
```

O [executor F01](f01_local.py) prepara cópias privadas temporárias da revisão A e dos arquivos de B verificados pelo manifesto 2. Usa o cache de dependências, um diretório de compilação por versão e ambiente mínimo. Executa apenas o [teste Rust `f01::compra`](f01.rs), primeiro em A e depois em B se A passar. Em ambas, a cópia de `ia.rs` monta o pedido e substitui o envio pela resposta fictícia da 1A em memória. Não há modo de envio externo, conexão HTTP, leitura de chave ou execução do aplicativo.

Cada lado recebe “No Sul, 2 kg de picanha por 150” em `2026-12-21`, sem histórico. O teste verifica o pedido, passa pelo esquema estrito, pela conversa e pelo SQLite em memória. Exige uma única compra ativa e uma linha, total de 15.000 centavos, custo calculado de 7.500 centavos/kg, resumo correto e ausência de pendência. A reentrega do mesmo ID deve recuperar a resposta sem nova interpretação nem duplicidade. Não conta como outro exemplo.

**Resultado local de 26/12/2026:** F01.1 passou em A e B. As duas versões registraram uma única compra no Sul e responderam “2 kg de picanha · R$ 150,00 (R$ 75,00/kg)”. A reentrega preservou a resposta e a única linha nas duas versões. Zero envios HTTP. O resultado cobre o processamento da mesma proposta fictícia; a interpretação espontânea pela Groq permanece pendente.

### Condições para uma eventual rodada externa de F01

Ainda são necessárias autorização específica para credenciais e envios e confirmação do uso exclusivo do plano Free, sem cobrança. Manter uma tentativa por versão, uma por minuto, sem retry ou redirecionamento, mesmo contrato e mensagem e bancos fictícios separados. Sem retorno simulado, correção da saída ou reenvio. Registrar a tentativa antes do envio e contabilizar falhas dentro das duas tentativas. Registrar o consumo informado e a latência por versão; uso ausente fica desconhecido. Parar no primeiro desvio, erro financeiro, falha técnica, 429, autenticação, consumo incerto ou risco de cobrança. Se A falhar, B fica pendente. O ensaio local não implementa esse acesso.

## Planejamento original dos 12 pares

Decisões iniciais do usuário: os 12 fluxos críticos abertos F01–F12 e manter livres ao menos 75% de cada limite diário para o piloto. Planejar no máximo uma chamada por minuto e 4.000 tokens **totais** por chamada. Os limites de referência foram comparados à captura fornecida pelo usuário, sem consulta ao serviço.

## Par e ordem propostos

- **A:** v0.4.0 `ff34a7c2b75b00342afb528dd132295af0ee3813`. **B:** [candidata 2](CANDIDATA-2.sha256) local, SHA-256 do manifesto `ba00f6fec343dbf924c2be43f1fc5bd4c2e069cbe7c6d6e08101781116b84f90`, 32/32 arquivos conferidos. HEAD restaurado e A têm a mesma árvore; o trabalho local de B não está no HEAD. Nenhuma 0.5.x nesta comparação.
- Uma unidade é o diálogo completo por ID, nas duas versões. Mesmos textos literais, ordem dos turnos, data sintética `2026-12-21`, relógio lógico e expectativas da [1A](fixtures.py). Em eventual comparação, SQLite em memória novo por ID e versão, conta e IDs fictícios, estado próprio a cada turno. Não transplantar contexto ou resposta entre versões. Alternar qual começa a cada par, A primeiro em F01, sem paralelismo. Conferir cada turno antes de prosseguir.
- As setas separam mensagens. Na pendência, preservar fatos e zero gravações ativas novas. Na conclusão, conferir também resposta, loja, data, item, quantidade, base, cotação, linhas ativas, preferências e ausência de pendência indevida. Valores em **centavos**. A última coluna soma os dois lados e só desconta `/ultima` (local obrigatório).

| Janela | Par | Textos fictícios nas duas versões | Resultado esperado | Máx. chamadas |
|---|---|---|---|---:|
| 1 | F01 | No Sul, 2 kg de picanha por 150 | Total da linha 15.000, direto | 2 |
| 1 | F02 | Peguei 2kg de vazio no Sul a 45 o quilo | 9.000, direto | 2 |
| 1 | F03 | Comprei 7 quilos de costela hoje no Mercado Sul → foi 35 reais o quilo, de boi | Preço → bovina, 7 kg, 24.500 | 4 |
| 1 | F06 | No Sul 2 kg de picanha → foi 89 o quilo, mas eram 3 e meio | Preço → 3,5 kg, 31.150 | 4 |
| 2 | F04 | Comprei 7 quilos de costela hoje no Mercado Sul → 30 o quilo → de boi | Preço → só espécie → 21.000 | 6 |
| 2 | F05 | No Sul 2 kg de picanha → foi 89 → o quilo | Preço → base uma vez → 17.800 | 6 |
| 3 | F07 | Na Loja 2 comprei 3 pacotes de pão de alho → 12,90 cada | Preço → filial 2, 3.870 | 4 |
| 3 | F10 | 2 kg de picanha no Sul a 80/kg → corrige, eram 3 kg, não mais 2 | 16.000 → corrigir para uma linha de 3 kg, 24.000 | 4 |
| 3 | F11 | 2 kg de picanha no Sul a 80/kg → peguei mais 3 kg de picanha pelo mesmo preço | 16.000 → manter original, duas linhas, 5 kg, 40.000 | 4 |
| 4 | F08 | 2 kg de picanha por 160 → foi no Mercado Sul | Só loja → 16.000 | 4 |
| 4 | F12 | No Sul 2 kg de picanha → /ultima → não entendi → 80 o quilo | Preço → manter → manter → uma única conclusão, 16.000 | 6 |
| 4 | F09 | No Nacional 2 kg de picanha, preço por kg 80 reais | 16.000, direto; 8.000 é erro financeiro | 2 |

A distribuição mantém F10/F11 juntos como contraste e deixa a cotação F09, com erro financeiro já reproduzido em A, por último. A regra de parada vale igualmente para A e B, inclusive num erro conhecido. Não completar um par depois de uma parada.

**Conferência local:** 12 pares, 25 turnos por versão, 50 no conjunto. Os [traços de A](turnos.jsonl.gz) e [de B](candidata.jsonl.gz) coincidem em texto, data e expectativa nos 25 turnos principais da 1A. Só o caminho HTTP fictício anterior: 19 interpretações em A e 18 em B; a diferença é F12.3, local em B. Esses 37 eventos dependiam das propostas simuladas. Não somar caminhos ou a repetição da 1B. O teto conservador é `2 × (25 − 1) = 48`, até 24 por versão. Cada resolução local custa zero e não dá direito a outra tentativa.

**Amostra já conhecida:** F01–F12 pertencem aos 128 abertos. A [reserva original da 1B](RESERVA.md) foi de 32 outros casos: 27/32 no primeiro congelamento, com erros financeiros em RG01.2 e RA02.1 e recusas em RC01.2, RI01.1 e RI04.1. Depois das correções, [32/32 em reexecução conhecida](REEXECUCAO.md). Nenhum dos 32 entra nos pares; não sobrou reserva inédita. A futura avaliação humana requer mensagens novas e isoladas.

## Cota do piloto e teto do ensaio

**Evidência fornecida pelo usuário:** na captura de “Current Limits” → “Chat Completions”, a linha `openai/gpt-oss-120b` coincide nos quatro limites com o [guia de operação](../../OPERACAO.md). O orçamento permanece igual. A imagem mostra os limites nominais da organização exibida. O saldo restante, o plano Free e a relação dessa cota com o piloto continuam sem confirmação. Até comprovar independência, considerar possível o compartilhamento.

| Janela | Limites exibidos: chamadas / tokens | Reserva mínima do piloto | Teto do ensaio A+B |
|---|---:|---:|---:|
| Minuto | 10 / 8.000 | 9 / 4.000 | 1 / 4.000 |
| Dia | 100 / 200.000 | 75 / 150.000 | 12 / 48.000 |
| Quatro janelas diárias distintas | — | Renovar a proteção a cada janela | 48 / 192.000 |

- Por dia, sobram teoricamente 25 chamadas e 50.000 tokens. `mín(25, piso(50.000 / 4.000)) = 12`. Cada bloco da tabela usa no máximo 12 × 4.000, deixando 13 chamadas e 2.000 tokens além da reserva se o saldo inicial estiver íntegro. Por versão: até 96.000 tokens no conjunto. Quatro blocos são um plano de distribuição, sem agendamento, recarga automática ou transferência de sobras.
- **Antes de qualquer envio futuro:** exigir autorização específica para credenciais e chamadas, confirmação da organização Free, retenção, limites efetivos, demais consumidores, saldos e reinícios de janela. Recalcular se algo mudar, sem elevar os tetos. Preservar ao menos 75% de cada limite diário, arredondando para cima; revalidar também a reserva por minuto. Se não puder garantir a reserva com uso concorrente, bloquear. Sem sondagem de cota por requisição.
- Reservar o pior caso do par completo no saldo diário e global antes de iniciá-lo. Antes de **cada** tentativa conferir em todas as janelas `saldo disponível − pior caso ≥ reserva`, separadamente para chamadas e tokens, e os tetos próprios do ensaio. Uma por janela móvel de 60 s, respeitando também as janelas do provedor. Exemplo histórico: se restarem 153.999 tokens/dia, uma tentativa de 4.000 já invadiria a reserva. Na dúvida, não iniciar.
- **Bloqueio técnico atual:** [ia.rs](../../src/ia.rs) não impõe limite de saída; `usage.total_tokens` só é consultado em teste após validação bem-sucedida. Para impor 4.000 antes do envio é necessário demonstrar um limite superior da entrada inteira (instrução, esquema, contexto e formatação) mais um limite efetivo de geração, incluindo raciocínio contabilizado. Aplicar a mesma condição aos dois lados. Média histórica, bytes de texto e contagem posterior não garantem o teto. Sem essa garantia, o orçamento executável continua zero. Nenhuma alteração no adaptador nesta sessão.

## Parecer de viabilidade sem rede · 26/12/2026

**Decisão do usuário: só documentação; manter o piso livre.** Mesmo o consumo anterior do piloto reduz a margem disponível para o ensaio. Os dois requisitos abaixo são cumulativos. Nenhuma evidência local autoriza o primeiro envio. O [conferidor](ensaio_sem_rede.py) verifica a distribuição da amostra contra a referência histórica; não mede tokens, consulta saldos, controla concorrência ou reserva capacidade.

### 1. Teto de 4.000 tokens totais

O [pedido](../../src/ia.rs#L77-L104) e a [instrução](../../src/instrucao.txt) são iguais em A e B. A [entrada do turno](../../src/conversa.rs#L367-L385) inclui data, mensagem e, conforme o estado, última compra ou rascunho com pergunta. Uma saída espontânea pode mudar a entrada seguinte. É preciso avaliar o pedido final de cada versão, inclusive nas continuações. O esquema estrito restringe a estrutura, mas não fixa o comprimento das listas e dos textos. `reasoning_effort=low` também não fixa um máximo.

| Alternativa | Evidência necessária antes de enviar | Consequência |
|---|---|---|
| Limite total nativo do provedor | Garantia de que, com este modelo e esquema, o serviço recusa sem exceder o teto ou limita **entrada + geração**, inclusive raciocínio e demais tokens contabilizados. | Preferível se existir. Uma recusa tardia, depois de contabilizar uma entrada excessiva, não basta. Suporte não confirmado. |
| Limite superior da entrada e teto da geração | Demonstrar `E` para a entrada inteira e impor `G ≤ 4.000 − E` no servidor. Confirmar o parâmetro aceito, sua unidade, abrangência do raciocínio e comportamento em erros. | Exige conhecer tokenizador, versão, formatação das mensagens, tokens especiais, inclusão ou transformação do esquema e quaisquer acréscimos do serviço. Se faltar uma parcela, `E ≥ 4.000` ou não houver geração admissível, bloquear. |

Na segunda alternativa, uma contagem local fiel ou uma margem superior comprovada serve para `E`. Uma margem arbitrária não resolve formatação desconhecida. Um `G` fixo só serve se couber até na maior entrada admissível; o dinâmico aproveita melhor o espaço, mas pode variar entre A e B. Usar a mesma regra nos dois lados e registrar os limites aplicados. Um corte pode invalidar o JSON: interromper, sem encurtar o contexto, mudar a instrução ou repetir a tentativa.

**Verificação de tamanho, em bytes UTF-8:** instrução 2.027; esquema reconstruído de `schema()` em JSON compacto 1.433; entrada compacta dos 37 eventos simulados com interpretação, 73–318. A soma desses três componentes foi 3.533–3.778 (máximo A em F03.2; B chegou a 3.767). Cálculo em memória sobre os mesmos traços e filtros do conferidor, campo `contexto` do registro com `chamadas == 1`, JSON sem espaços e sem escapar caracteres não ASCII. Não representa a formatação interna do serviço nem estabelece um teto para outras continuações. Não deduzir um saldo de geração desses bytes.

`usage` é evidência posterior. Hoje, erro HTTP, truncamento ou falha de formato podem encerrar `ler` antes da leitura de uso. Timeout, interrupção do fluxo de resposta e contagem apenas do texto visível não limitam a geração no servidor. Também é preciso confirmar se o débito de cota, inclusive eventual reserva antecipada pelo provedor, pode superar o total de tokens gerados e de entrada. Se o pior débito não couber no orçamento de 4.000, bloquear.

### 2. Piso livre e concorrência

Para cada limite diário efetivo `L` (chamadas e tokens separadamente), exigir `saldo disponível − custo adicional ≥ teto(3 × L / 4)`, com arredondamento para cima. Descontar consumo e compromissos em aberto exatamente uma vez. Nenhum crédito por consumo anterior do piloto. Se o saldo, o instante de renovação, o tipo de janela ou qualquer débito em trânsito for incerto, bloquear. As janelas de minuto têm exigências próprias; os 75% são diários.

| Operação, com os limites exibidos | Pior custo A+B (chamadas / tokens) | Saldo diário mínimo antes da reserva (chamadas / tokens) |
|---|---:|---:|
| Uma tentativa | 1 / 4.000 | 76 / 154.000 |
| Primeiro par F01 completo | 2 / 8.000 | 77 / 158.000 |
| Par F04 completo | 6 / 24.000 | 81 / 174.000 |
| Bloco completo, se reservado de uma vez | 12 / 48.000 | 87 / 198.000 |

Os valores da tabela pressupõem ausência de outros compromissos pendentes. Com 154.000 tokens uma tentativa deixa exatamente 150.000; com 153.999, bloquear mesmo que haja chamadas de sobra. Se o piloto já usou 3.000 dos 200.000, o bloco inteiro não cabe. Para o minuto histórico, uma tentativa exige saldo de 10 chamadas **e** 8.000 tokens para deixar 9 e 4.000. Espaçar os envios do ensaio não controla o consumo alheio.

| Alternativa | Consequência para o piloto |
|---|---|
| Cota Free já existente, permitida e comprovadamente independente em todos os limites | Evita disputar a reserva do piloto. Confirmar isolamento efetivo, limites e autorização próprios; manter os tetos do ensaio. Outra chave na mesma cota não demonstra isolamento. |
| Reserva atômica no provedor ou controle único de todos os consumidores | Em cota compartilhada, a verificação e a reserva devem ser indivisíveis em relação aos demais débitos. Exige saldo confiável, operações em trânsito, janelas reais, persistência após falha e prioridade do piloto. Um controle externo ao provedor só serve se cobrir todos os acessos. |
| Exclusividade comprovada durante a operação | Pode dispensar coordenação simultânea se também houver saldo inicial confiável, nenhum débito pendente e controle até a contabilização. Horário de pouco uso não prova exclusividade. Não parar ou alterar o piloto para obtê-la. |

Exemplo de disputa: com 154.000 tokens livres, outro consumidor usa 1.000 entre a leitura e o débito de 4.000. Restariam 149.000. Um contador local, uma captura de saldo ou cabeçalhos da resposta anterior não impedem essa violação.

Em eventual execução autorizada, reservar o par no orçamento diário e global, revalidar o restante antes de cada tentativa e consumir a parcela já reservada sem cobrá-la duas vezes. Conferir também o minuto e os 60 s móveis. Não presumir renovação por meia-noite local. Se o piloto precisar da margem ou a janela mudar sem nova garantia, parar mesmo com o par incompleto. Registrar a tentativa antes do envio; em falha de consumo incerto, manter o pior débito e interromper, inclusive após reinício.

**Transporte:** o [cliente de B](../../src/main.rs#L37-L40) desativa redirecionamento e retry. A desativa redirecionamento, mas mantém o padrão de `reqwest` 0.12.28, que admite repetição de certas falhas de protocolo (fonte local `src/retry.rs`, seção `Defaults`). `FnOnce` limita a invocação do interpretador. Uma comparação futura precisa desativar explicitamente essas repetições também no transporte de A, em cópia isolada, e registrar a instrumentação comum. Nenhuma versão foi alterada.

**Situação:** os quatro limites exibidos conferem com o planejamento. Faltam comprovação do teto total e do débito, confirmação do plano Free aplicável ao ensaio, saldos, janelas e garantia de isolamento ou coordenação. Só reconsiderar o ensaio com essas evidências e autorizações específicas. Não consultar serviços nem enviar sondas para obtê-las nesta etapa sem rede.

## Parada e registro em eventual validação autorizada

1. Manter Groq Free `openai/gpt-oss-120b`, esquema estrito, `reasoning_effort=low`, `temperature=0`, mesmo contrato e instrução. Preservar a saída espontânea, sem injetar propostas, editar extrações ou completar mensagens. Conferir ausência de retry e redirecionamento em ambos os clientes, além do `FnOnce`. Zero ou uma chamada por mensagem; contar tentativa mesmo sem resposta, sem chamadas de aquecimento ou reteste.
2. **Interromper toda a rodada imediatamente** no primeiro erro financeiro, sucesso falso, alteração indevida, perda de fato ou linha, duplicidade, vazamento, ciclo de perguntas, segunda tentativa ou tentativa de enviar comando local. Registrar versão, ID e primeiro desvio. Uma recusa segura é falha de conclusão se a compra era válida. Se a continuação perder o contexto necessário, encerrar esse diálogo sem improvisar mensagens.
3. Parar também por 429, autenticação/permissão, timeout, falha de transporte, resposta truncada ou inválida, consumo incerto, cota em risco, teto alcançado ou próxima operação sem margem. Sem retry, troca de plano, chave ou provedor. Sem retomada automática. Registrar a parte ausente como pendente.
4. Por versão, ID e turno: resolução local ou chamada, uso informado de entrada/saída/total, latência da IA e do turno, pergunta necessária ou evitável, pedido de reformulação, resposta, estado anterior/posterior e conclusão. Sem segredos ou dados reais. Relatar também tentativas falhas e pares incompletos, sem imputar consumo zero quando desconhecido.
5. Registrar no relatório local futuro os numeradores e denominadores por versão e pares discordantes nos IDs comparáveis. Metas propostas: ≥98% de simples diretas corretas (F01, F02, F09), ≥95% de diálogos concluídos corretamente em todos os turnos (até 12), ≤5% de perguntas evitáveis entre as perguntas feitas. Sem perguntas, taxa indisponível. Separar cobertura, falhas e interrupções. Informar incerteza (por exemplo, intervalo de Wilson de 95% por proporção, descritivo); seleção intencional e inícios repetidos limitam a interpretação. Mesmo 12/12 seria diagnóstico. Telegram, validação humana e ativação exigem decisões separadas.

## Reprodução estática

Na raiz de `brasa-dev-v060`, sem aplicativo, suíte Rust, testes ignorados ou acesso externo:

```sh
umask 077
export CARGO_NET_OFFLINE=true
sha256sum docs/v0.6.0/CANDIDATA-2.sha256
sha256sum -c docs/v0.6.0/CANDIDATA-2.sha256
python3 -I -B docs/v0.6.0/ensaio_sem_rede.py
git diff --check
```

O conferidor valida os hashes dos JSONL descompactados, a seleção dos pares, ordem dos turnos, expectativas, comando local, chamadas simuladas e orçamento. Não mede tokens nem latência e não habilita a etapa externa.
