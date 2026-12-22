# Brasa · Integridade financeira e conversa contextual

**Estado: proposta para implementação em outra sessão.** Base: [v0.4.0](https://github.com/54BO/brasa/tree/v0.4.0), `ff34a7c2b75b00342afb528dd132295af0ee3813`. Dois marcos locais, **v0.4.1** e **v0.5.0**. O [plano de testes e aceite](docs/v0.5.0/ACEITE.md) é parte obrigatória desta especificação.

## 1. Pedido pronto para a próxima sessão

> Implemente no projeto Brasa os dois marcos de `SPEC-v0.5.0.md` e `docs/v0.5.0/ACEITE.md`. Leia ambos por inteiro e confira a base e as mudanças locais antes de editar. Comece reproduzindo as falhas em testes; implemente e valide primeiro a integridade financeira, depois a conversa contextual. Crie e execute toda a bateria local, incluindo conversas inéditas, testes adversariais, migração e falhas. Compare com a v0.4.0 e entregue resultados reproduzíveis, documentação e riscos pendentes. Preserve o Rust, o orçamento gratuito e os dados. Trabalhe isolado do piloto. Não use dados reais, credenciais, rede de IA ou Telegram, banco em uso, serviço ativo, publicação ou deploy sem autorização específica. Se uma decisão de produto ou acesso externo for indispensável, pergunte e avance no que for independente.

### Ambiente e referências

- Projeto local `~/Projects/brasa`; repositório privado `54BO/brasa`. Em outra máquina, usar clone autorizado com estes dois documentos. Conferir `git status -sb`, `git rev-parse HEAD`, `Cargo.toml` e `Cargo.lock`. Se a base avançou, adaptar; nunca redefinir a branch ou apagar alterações alheias.
- Ler [README](README.md), [operação](OPERACAO.md), [aceite anterior](docs/v0.4.0/ACEITE.md), [resultados e falhas](docs/v0.4.0/RESULTADOS.md), [casos](docs/v0.4.0/casos.json) e [extrações fictícias](docs/v0.4.0/extracoes-groq.json). [Especificação anterior](SPEC-v0.4.0.md) é referência histórica. Preservar comportamentos aceitos salvo mudança explícita aqui.
- Linux, Rust estável, Cargo, pkg-config, OpenSSL e SQLite ≥ 3.38 com JSON. Usar cópia limpa dos fontes sem `.env`, bancos, WAL, backups ou logs; banco em memória ou diretório temporário privado com `umask 077`. Usar `CARGO_TARGET_DIR` exclusivo. Nunca iniciar a aplicação normal nem `--terminal` nos testes locais: este último chama a Groq.
- Manter Rust, SQLite, Telegram privado, `reqwest`, Groq Free `openai/gpt-oss-120b`, JSON estrito, inicialmente `reasoning_effort=low`, `temperature=0`. Sem agente autônomo, nova infraestrutura, fallback pago, dependência de outro modelo ou troca de provedor. Evitar dependências novas; justificar custo e necessidade se alguma for indispensável.
- Fora do escopo: voz, imagens, WhatsApp, painel, relatórios históricos, busca em toda a conta, despesas planejadas, múltiplos rascunhos simultâneos e memória integral de chat. Preservar funcionamento de compras por texto. Não executar instruções de publicação de documentos anteriores.

## 2. Resultado esperado e divisão de responsabilidades

Um churrasqueiro deve poder escrever de forma curta, corrigir-se, responder com mais de uma informação e fazer uma pergunta sobre a última compra sem perder o que já informou. Evitar perguntar o que já se sabe. Uma interpretação plausível pode estar errada mesmo quando a conta fecha.

| Quem | Responsabilidade | Limite |
|---|---|---|
| IA | Interpretar intenção, negação, hipótese, referência, escopo, produto, valor e sua base; indicar dados ausentes ou conflitantes e trechos que fundamentam a leitura. | Só propõe. Sem SQL, acesso ao banco, decisões de permissão, confirmação, cálculo final ou texto de sucesso. |
| Rust | Autorizar, escolher contexto, verificar evidências e estado, resolver referências únicas, calcular, confirmar, persistir e responder. | Não substituir uma operação por outra por palavra isolada nem preencher lacunas por plausibilidade comercial. |
| Cliente | Esclarecer ambiguidades e autorizar efeitos sensíveis em linguagem explícita. | Uma confirmação vale apenas para a proposta atual daquela conta. |

**Regra de decisão:** proposta válida + evidência compatível + alvo único + estado permitido → executar ou pedir a confirmação exigida. Informação faltante → guardar apenas os fatos validados e perguntar o mínimo. Contradição relevante → preservar o original, apresentar alternativas e pedir decisão. Resposta inválida, falha técnica ou ação incompatível → nenhuma mudança de domínio. Nunca tratar concordância entre modelo e cálculo como prova de intenção.

Exemplo: “corrige, eram 3 kg de picanha por 80 o kg, não mais 2”. Com uma linha anterior de 2 kg a R$ 80/kg, a operação é substituir 2 por 3, resultando em R$ 240. Se a IA sugerir adicionar, o Rust não soma nem escolhe silenciosamente outra interpretação. Pergunta: “Tu quer trocar os 2 kg por 3 kg ou acrescentar mais 3 kg?”. Só aplicar após resposta inequívoca.

## 3. Onde trabalhar

| Fonte na v0.4.0 | Revisão necessária |
|---|---|
| `src/ia.rs`, `src/instrucao.txt` | Contrato do provedor, instruções curtas, esquema estrito, limites e adaptação para as operações internas. |
| `src/conversa.rs` | `receber`, `processar`, `concluir`: idempotência, contexto, decisão, pendências e resposta. Revisar bloqueios globais por `?`, expressões e datas; não retirar salvaguardas sem substituição testada. |
| `src/conversa/correcao.rs` | `aplicar`, especialmente a condição na linha 95: separar adicionar, substituir e completar. Preservar linhas e lojas não citadas. |
| `src/evidencia.rs`, `src/compra.rs` | `conferir`, especialmente linhas 320–354: separar verificação e inferência de base; conferir quantidades, unidade, embalagem e totais antes de calcular. |
| `src/conversa/respostas.rs` | `direta`, `preencher_preco`, `complemento_kg`: não consumir metade de uma resposta composta nem entrar em repetição infinita. |
| `src/conversa/banco.rs`, `src/banco.sql`, `src/locais.rs`, `src/produtos.rs` | Persistência, isolamento, compatibilidade, rascunhos e aprendizado por conta. |
| `src/telegram.rs`, `src/main.rs`, `src/aceite.rs`, `src/testes.rs` | Transporte, privacidade, testes locais, medições sem segredos. |

Os nomes e números de linha são referências da base. Preferir funções pequenas e tipadas. Evitar uma reescrita integral ou um segundo interpretador de português. Para cada regra antiga removida, registrar o risco coberto, sua substituição e os testes.

## 4. Marco v0.4.1 · Integridade financeira

Entregar separadamente e antes de ampliar a conversa. Manter inicialmente o contrato do modelo para isolar o efeito das correções. Se faltar representação para dois preços, manter a segunda evidência no domínio local até ampliar o contrato. Não exigir que o modelo calcule.

1. **Operação por linha.** Ausência de operação numa correção indica edição de campos, nunca adição implícita. “Mais” sozinho não autoriza somar. Distinguir acréscimo explícito, substituição, valor anterior negado, retirada e comparação. Uma indicação em um item não altera os demais. Se a leitura conflitar com a negação ou o alvo, esclarecer. Exigir compatibilidade entre alvo, loja, produto, variante e linha; posição só tem sentido dentro do contexto enviado. Não usar o primeiro candidato por conveniência.
2. **Evidência localizada.** Verificar trechos na mensagem original, associando números com unidade e finalidade no item correto. Aceitar normalização documentada de acentos, espaços, pontuação e decimais sem perder sinal, negação, separadores ou escopo. Não aceitar trecho inventado, preço de outra linha, conteúdo da embalagem como quantidade, data ou filial como preço. Valor antigo negado não é valor novo. Distinguir negação linguística de valor monetário negativo. Se não houver evidência suficiente, perguntar. Não exigir que o usuário repita campos inalterados já validados.
3. **Preço.** Distinguir `item` (total da linha), `unidade` comercial, `medida` com denominador e `incerta`. Aceitar cotação antes ou depois do número, “preço por kg 80 reais”, “80/kg”, “80 o quilo”, “cada” e total explícito. `2 kg por 98` mantém a convenção de total da linha; `2 kg 80` continua ambíguo. Não limpar base/cotação válida porque uma regra não reconheceu a construção. Se a evidência isolada for inequívoca, pode suprir um campo omitido; divergência explícita exige esclarecimento. Manter testes F01–F07 e seus resultados permitidos.
4. **Conferência independente.** Permitir cotação e subtotal explícitos na mesma linha. Calcular pela cotação, comparar ao subtotal fornecido, depois aos totais declarados por loja e por conjunto. Não duplicar valores, ratear nem deduzir preço ausente por diferença. Bases ou valores incompatíveis → mostrar valores e diferença, manter pendente. Uma retificação explícita substitui a alegação anterior correspondente. Não perpetuar totais calculados antigos como declarações do cliente.
5. **Aritmética.** Reutilizar `Quantidade` em milésimos, centavos inteiros e intermediários com operações verificadas. Preservar limites técnicos, dimensões, conversões, regras de arredondamento e indicação `≈` da v0.4.0. Sem ponto flutuante para contabilizar; arredondar o subtotal uma vez e somar subtotais em centavos. Não inferir conteúdo desconhecido. Sem faixas comerciais de preço. Rejeitar zero, negativos, precisão inválida e estouro, sem truncar.
6. **Correções.** Se mudar só quantidade, manter total quando a base é `item`, recalcular quando é `unidade` ou `medida`. Não reaproveitar custo médio arredondado como cotação. Na mudança de unidade, exigir compatibilidade dimensional e significado preservado; senão, pedir nova base. “Mesmo preço” só com referência única, cotação aplicável e autorização explícita. Não copiar dados da compra anterior para uma nova compra independente.
7. **Integridade.** Aplicar todas as mudanças numa cópia do conjunto e validar o resultado inteiro, inclusive após adição ou remoção. Nenhuma alteração parcial se uma linha falhar. Conferir novamente no momento da confirmação. Nunca remover o último item silenciosamente: orientar `/desfazer` ou `/cancelar` conforme o estado. Registrar aprendizado somente na conclusão bem-sucedida.

**Saída do marco:** reproduções que falham na base e passam na candidata, regressão completa, comparação de estados persistidos e nenhuma gravação financeira incorreta nos testes. Não ativar o marco. Preservar uma forma de testar v0.4.1 separada da v0.5.0.

## 5. Marco v0.5.0 · Conversa e contrato

### 5.1 Fluxo de uma mensagem

1. Validar chat privado e conta permitida antes de consultar IA. Recuperar resposta já gravada para a mesma conta e ID antes de qualquer interpretação. Obter estado da conta e data do envio UTC−03.
2. Resolver localmente comandos e respostas completas, curtas e inequívocas para a pergunta atual. O caminho local só pode consumir a mensagem se a interpretar inteira. “Sim, mas…” não é um “sim”. Não modificar o rascunho ao tentar um caminho local que depois precise da IA.
3. Se necessário, fazer **uma única requisição** à Groq com contexto mínimo e saída estrita. Manter o limite arquitetural atual (`FnOnce` ou proteção equivalente), inclusive em falhas, conflitos e respostas inválidas. Sem repetição automática, etapa de redação por IA ou tentativa de reparar JSON com outra chamada.
4. Adaptar a resposta para uma proposta interna tipada. Submeter propostas locais e da IA às mesmas regras de domínio. Separar validação de formato, evidências, transição de estado, cálculo e persistência. Não executar texto livre do modelo.
5. Persistir de forma atômica o resultado permitido e a resposta por ID. Enviar sucesso somente após commit. Se o envio falhar, a reentrega deve recuperar a resposta sem nova compra. Não introduzir transação de escrita longa durante a rede; se mudar fronteiras da transação, revalidar ID e estado antes de gravar. Não alterar concorrência sem necessidade.

### 5.2 Contrato mínimo da proposta

Definir e documentar o esquema exato implementado, com exemplo válido por intenção e exemplos inválidos. Não acoplar o JSON do provedor diretamente ao formato persistido. A tabela define semântica, não exige replicar nomes ou inflar o prompt.

| Informação | Requisito |
|---|---|
| Intenção | Distinguir nova, completar pendência, corrigir conjunto ativo, consultar último conjunto, esclarecer e não registrar (negação integral, plano, hipótese, venda, conversa fora de escopo). Sem ação financeira padrão. |
| Referência | Loja/data, alvo e linha no recorte da conta, produto e qualificadores quando presentes. Distinguir identidade do alvo e novo valor. Jamais aceitar IDs internos da base ou conta vindos da IA. |
| Mudanças | Por linha: editar, adicionar, remover ou trocar. Enviar somente campos alterados; ausente/nulo significa preservar em edição, desconhecido em nova. Remoção explícita, nunca inferida de campo ausente. Distinguir quantidade anterior citada e nova quando ambas aparecem. |
| Dados | Quantidade, unidade, embalagem e conteúdo, preço em centavos, base, cotação, subtotal declarado opcional, totais por loja e conjunto com evidências independentes. |
| Evidência e incerteza | Trechos literais por linha e, quando necessário, por alteração/valor. Distinguir afirmação, negação e incerteza. Não inventar evidência. Preferir motivo estruturado de dúvida e alvo, sem texto arbitrário para retransmissão. |
| Consulta | Escopo limitado ao último conjunto ativo da conta, total ou linha/loja inequívoca. Não executar consultas livres, classificação inferida de despesas ou SQL gerado. |

Manter `json_schema` estrito, campos requeridos anuláveis onde apropriado, enumerações fechadas, `additionalProperties:false` e validação local inclusive de objetos aninhados, cardinalidade, precisão e limites. Rejeitar combinações impossíveis (consulta com mutação, edição sem alvo, ação desconhecida, data futura, campos extras). Testar esquema real enviado pelo adaptador. Separar compatibilidade com fixtures antigas da aceitação de respostas novas em produção.

Reescrever instruções com exemplos contrastantes curtos: “mais 2” × “não mais 2”, cotação × total, plano × pedido de anotação, correção × compra independente, negação parcial. Tratar mensagem, nomes, rascunho e contexto como dados não confiáveis. Não solicitar cadeia de raciocínio. Não elevar esforço, temperatura ou tamanho do histórico para compensar uma falha sem experimento aprovado.

### 5.3 Contexto e memória

- Enviar data, mensagem e estado mínimo: tipo de pendência, campo esperado, referência da loja/linha, valores relevantes e alternativas já apresentadas. Exemplo conceitual: `{"estado":"pendente","campo":"preco","alvo":1,"linha":2,"produto":"carvão","quantidade":1,"unidade":"saco"}`. Incluir outros candidatos necessários para referências e correções; não esconder uma ambiguidade truncando a lista.
- Na ausência de pendência, usar recorte compacto do último conjunto ativo quando necessário, com referências estáveis. Preservar ordem e qualificadores; não enviar cálculos redundantes, chaves internas, IDs de Telegram, nomes de perfil, catálogo, histórico completo ou dados de outra conta. Comparar tamanho para 1, 6 e 12 itens. Medir se omitir contexto prejudica “aquele”, “lá”, “o segundo”, “mesmo preço”. Não descartar contexto por um atalho não testado.
- Persistir somente fatos estruturados necessários, pergunta e estado, respeitando as garantias de privacidade atuais. Não adicionar transcrições, respostas brutas da IA, trechos de evidência desnecessários ou logs com texto real. Testar reinício em cada estado. Não criar memória de longo prazo além das preferências existentes.

### 5.4 Transições e respostas

| Situação | Comportamento obrigatório |
|---|---|
| Compra completa | Salvar uma vez; resumo com lojas, itens, valores e total derivado do resultado efetivo. Até 12 itens no conjunto, todas as lojas na mesma transação. |
| Falta dado ou há divergência | Preservar fatos seguros, pedir só o necessário, aceitar resposta composta vinculada ao alvo. Sem compra ativa nova antes da conclusão. Correção pendente mantém original ativo. |
| Confirmação com ressalva | Interpretar a mensagem inteira. Se mudar efeito sensível, renovar a proposta e exigir confirmação nova. Não tratar “sim, mas…” ou resposta do modelo como autorização. |
| Dúvida de grafia ou local | Preservar catálogo, família, espécie, marca, raça, preparo, filiais e decisões por conta. `👍` isolado só confirma grafia; nunca autoriza remoção, troca, duplicidade ou desfazer. Recusa simples de grafia mantém literal. |
| Alterações sensíveis | Troca/remoção e realocação de item entre lojas exigem prévia clara e confirmação textual explícita. Mostrar antes/depois quando relevante. Se não for possível identificar origem e destino sem dúvida, perguntar antes de propor. |
| Pergunta durante pendência | `/ultima` e consulta inequívoca ao último conjunto ativo não consomem resposta pendente; diferenciar total já salvo de rascunho. Se a referência puder ser a ambos, esclarecer. Não alterar saldo ou preferências. |
| Mudança de assunto | Não fundir compra independente com rascunho. Lembrar o que falta e oferecer concluir ou `/cancelar`. Plano, hipótese, orçamento e venda nunca geram compra. Negação parcial conserva apenas itens afirmados com clareza. |
| Pergunta terminada em `?` | Distinguir “consegue anotar?” de “quanto gastaria?”. Se a intenção não for clara, perguntar sem gravar. Não liberar mutações apenas por classificação do modelo. |
| Comando | Preservar `/start`, `/ajuda`, `/ultima`, `/cancelar`, `/revisar`, `/desfazer` e equivalentes locais. Desfazer no conjunto de várias lojas permite uma ou todas. Não ampliar poderes da IA para apagar dados. |
| Repetição | Mesmo ID recupera resposta. Outro ID com mesmo texto de nova compra, aparados espaços nas pontas, mesma conta e grupo ativo, de 0 a 120 s inclusive: confirmar se é outra compra. Preservar comportamento fora da janela. |
| Fora de escopo ou falha | Explicar limite ou como retomar. Não inventar dados. Se a mesma pergunta não resolver, oferecer alternativas concretas, exemplo curto e cancelamento sem laço de repetição. |

Português brasileiro informal, direto, natural no RS, sem caricatura. Respostas locais com dados verificados, moeda e unidades legíveis; orientar sem jargão. Ex.: “Foram R$ 80 no total ou por quilo?”; “Corrigi de 2 para 3 kg a R$ 80/kg. Novo total: R$ 240,00.” Nunca reproduzir afirmação de sucesso escrita pela IA. Uma mensagem deve distinguir claramente salvo, pendente, consultado, cancelado e falha. Evitar confirmação extra para compras completas e inequívocas.

## 6. Confiabilidade e operação

- Manter isolamento por conta em todas as buscas, respostas, referências, confirmações, preferências e duplicidades. Preservar banco, associações, datas, agrupamentos, linhas, histórico, views `compras_ativas` e `itens_comprados`, revisões de lojas e aprendizado existente. Sem revisão retroativa automática de preços.
- Preferir compatibilidade sem migração. Se inevitável, versionar banco e rascunho de forma independente, migrar em transação, recusar formato mais recente, validar reabertura idempotente e caminho desde v0.3.1 e v0.4.0 com fixtures fictícias. Erro de leitura não autoriza apagar estado ou substituí-lo por vazio. Documentar recuperação e reversão usando binário e backup compatíveis.
- Em timeout, HTTP 429, 5xx, recusa, resposta truncada ou malformada, indisponibilidade e erro de SQLite: evitar efeitos parciais, preservar pendência anterior e responder honestamente. Distinguir indisponibilidade de interpretação ambígua. Manter comandos locais utilizáveis sem cota. Não registrar URLs com token, cabeçalhos de autorização, prompts, IDs ou dados comerciais em logs.
- Preservar execução leve e sequencial, um único processo de polling, sem serviços adicionais. Não alterar `.env`, bot, serviço, backups ou banco reais. Não publicar cliente, conversas, chaves ou identificadores em código, testes, relatórios ou Git.

## 7. Entrega e decisão

1. Implementação em duas etapas verificáveis, com mudanças de comportamento explicadas, testes e [matriz de aceite](docs/v0.5.0/ACEITE.md) integralmente atendida. Manter `Cargo.toml` e `Cargo.lock` coerentes; não criar tags ou Releases.
2. Entregar fixtures fictícias versionadas, comandos reproduzíveis, esquema e transições documentados, README, guia operacional e changelog alinhados ao estado real. Não apresentar versão candidata como ativa.
3. Gerar `docs/v0.5.0/RESULTADOS.md` com comparativo da base e candidatas, resultados por caso e por etapa, falhas não resolvidas, impacto em privacidade, desempenho, consumo e recuperação. Distinguir observado, simulado, estimado e pendente. Nenhuma alegação de melhoria do modelo baseada somente em testes locais.
4. Dar parecer explícito por marco: aprovado localmente, bloqueado, pendente de validação externa ou apto para avaliação de ativação. Se houver erro financeiro ou regressão de isolamento, corrigir e repetir antes de recomendar. Sem autorização de rede, finalizar a parte local e listar o experimento pendente.
5. **Ativação é outra decisão.** Se solicitada depois, seguir [procedimento anterior](docs/v0.4.0/RESULTADOS.md#ativação-e-recuperação), ajustar versão e caminho do serviço somente na implantação, ensaiar restauração, conferir dados e disponibilidade, manter uma instância e plano de reversão. Não restaurar backup sobre gravações novas sem reconciliação.
