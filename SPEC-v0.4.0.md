# Brasa v0.4.0 — Confiabilidade e experiência de conversa

**Documento histórico de planejamento.** Para o escopo entregue, consulte o [histórico](CHANGELOG.md) e os [resultados](docs/v0.4.0/RESULTADOS.md).
Base: [54BO/brasa, v0.3.1](https://github.com/54BO/brasa/tree/v0.3.1), commit `32c15d2de4cfd9cb0a00bb35b2d1196e7939d3d9`. Pasta local: `~/Projects/brasa`. Data da especificação: 18/12/2026.

## 1. Instrução para iniciar outra sessão

> Implemente o marco Brasa v0.4.0 em Rust. Leia `SPEC-v0.4.0.md` por inteiro e abra os anexos da seção 2 antes de editar. Verifique a versão e as mudanças locais; preserve trabalho existente. Explique a sequência de implementação e esclareça comigo as decisões de produto ainda abertas que afetarem o comportamento. Comece pelos testes de regressão e trabalhe em banco descartável. Entregue as cinco frentes, migração, testes, documentação e relatório comparativo. Não use conversas ou dados reais nos testes. Não publique, altere o banco em uso, reinicie o bot ou habilite serviços pagos sem autorização específica. Não amplie o escopo para áudio, fotos ou dashboard.

O pedido acima só deve ser executado quando o responsável solicitar a implementação. Em outra máquina, use um clone autorizado ou o código-base do pacote portátil. Os anexos desta especificação são locais e podem ainda não constar na branch remota. Se a base já avançou, compare as mudanças e adapte; nunca redefina a branch para a tag antiga.

## 2. Índice obrigatório

| Referência | Para que serve |
|---|---|
| [Especificação original e revisões](SPEC.md) | Regras anteriores, decisões do cliente e exemplos que devem continuar funcionando. Esta especificação prevalece nos conflitos. |
| [Operação do piloto](README.md) · [configuração sem segredos](.env.example) | Compilação, dependências, terminal, limites, privacidade e variáveis. O pacote não contém `.env` preenchido. |
| [Diagnóstico da v0.3.1](docs/v0.4.0/Testes-Brasa-v0.3.1.md) | Evidência: sintomas observados, resultados com Groq, falhas simuladas e testes que passaram. |
| [CSV de diagnóstico](docs/v0.4.0/Brasa-casos-v0.3.1.csv) | 2.563 casos que não chegaram diretamente à família original. Inclui perguntas desejáveis. UTF-8 com BOM, separador `;`. |
| [Entradas reproduzíveis](docs/v0.4.0/casos.json) | 24 mensagens, 7 retestes, IDs fictícios de conversa, data de referência e matrizes de cálculo. |
| [Critérios de aceite](docs/v0.4.0/ACEITE.md) | Resultados esperados, reconstrução dos testes de volume, falhas bloqueadoras e evidências de entrega. |
| [Catálogo inicial](catalogo.txt) | 231 famílias, 508 chaves normalizadas, dez categorias. Fonte de termos comuns. |
| [Cargo.toml](Cargo.toml) · [Cargo.lock](Cargo.lock) | Rust 2024, dependências e perfil de release da base. |

### Mapa do código atual

| Arquivo | Pontos de intervenção |
|---|---|
| [main.rs](src/main.rs) · [telegram.rs](src/telegram.rs) | Entrada, `--terminal`, autorização, `getUpdates`, indicação de digitação, relógio UTC−03 e reentregas. O terminal lê uma linha por vez; testar mensagens multilinha no serviço de conversa. |
| [ia.rs](src/ia.rs) · [instrucao.txt](src/instrucao.txt) | `schema`, `Groq::ler`, vocabulário, JSON estrito, contexto e ações. Hoje só há `compra` singular e a IA já converte medidas. |
| [conversa.rs](src/conversa.rs) | `responder` e `processar`: transação, cache de respostas, rascunho, correção, ordem das perguntas. Hoje a proteção contra perda de itens é restrita ao rascunho. |
| [compra.rs](src/compra.rs) | `Item::total`, `Compra::validar`, `pendencia`, `resumo`. Hoje `quantidade` usa `f64`, uma só unidade e `base` sem denominador de cotação independente. |
| [produtos.rs](src/produtos.rs) | `buscar`, `compor`, `generico`, `sugestao`, `conferir`, `responder`, `vincular`. Revisar a preferência por prefixos e a dependência do texto da pergunta. |
| [locais.rs](src/locais.rs) | `chave`, `formatar`, `distancia`, `conferir`, `revisar`, `decidir`. Normalização, memória por conta, filiais e revisão do legado. |
| [banco.sql](src/banco.sql) | Tabelas e views. `familias_itens` usa posição, `itens_comprados` recalcula valores e `compras_ativas` resolve o nome do local. Evitar divergência SQL/Rust. |
| [testes.rs](src/testes.rs) | 16 testes locais da base e um teste externo ignorado por padrão. Ampliar com casos determinísticos do anexo. |

## 3. Produto e limites

Um churrasqueiro gaúcho deve conseguir contar compras em português, com o celular na mão, como falaria com um gestor. A mensagem pode ter abreviações, erros, vários produtos, fornecedores e correções. Uma compra clara deve ser registrada diretamente. Perguntar apenas o necessário, em linguagem natural, preservando o que já foi informado. Resumir depois de persistir.

**Manter:** Rust leve, SQLite local, Telegram privado por lista de IDs, isolamento por conta, Groq Free `openai/gpt-oss-120b` com JSON estrito, um processo de polling, uma conversa pendente por conta. Mostrar estabelecimento, data, quantidades, valor da linha, preço por unidade e totais. Preservar `/start`, `/ajuda`, `/ultima`, `/revisar`, `/cancelar`, `/desfazer` e equivalentes naturais. Não exigir comandos para registrar.

**Fora do marco:** áudio, OCR, notas fiscais, WhatsApp, painel, tela administrativa, login, estoque, simulações, hospedagem, troca de provedor ou cobrança. Manter o catálogo consultável para a futura edição manual.

**Invariantes:** toda linha exige produto, quantidade positiva, unidade, preço e base inequívoca; toda compra exige fornecedor e data. Data omitida = dia do envio em UTC−03; preservar a data original nas continuações. Não lançar planos, orçamentos, perguntas, vendas ou compras negadas. Nunca ratear, inventar, deduzir por diferença ou copiar preço anterior sem referência explícita e inequívoca. Aceitar produtos novos sem forçar classificação.

## 4. Cinco frentes de implementação

### F1 — Dinheiro e integridade das correções · bloqueadora

1. A IA extrai fatos e intenção. O Rust confere sua coerência com trechos da mensagem e com o estado anterior. Preservar sinais de preço, quantidade, moeda, denominador e total. Ex.: `cada`, `por pacote`, `/kg`, `tudo`, `deu`, `no total`. Se a IA contradisser uma indicação explícita, resolver deterministicamente quando só houver uma leitura possível ou perguntar. Proibir confirmação silenciosa de interpretação duvidosa.
2. Usar centavos inteiros e quantidades decimais exatas, representáveis em milésimos. Operações verificadas para evitar estouro; rejeitar negativos, zero, precisão excessiva ou unidade incompatível. Calcular cada linha com a razão exata, arredondar uma vez ao centavo mais próximo, metade para cima. Somar os centavos arredondados. Não reconstruir o total a partir de um unitário arredondado. Usar `≈` quando necessário e formato brasileiro.
3. Preço solto para quantidade diferente de uma unidade exige esclarecimento: “Os R$ 80 eram pelo quilo ou pelos 2 kg?”. Se o total geral declarado divergir, mostrar os dois valores e manter pendente. Se só houver total de vários itens, pedir os preços individuais. Valores incompatíveis com a escala das medidas devem ser bloqueados. Não adotar faixas arbitrárias que rejeitem compras legítimas.
4. Toda correção parte do registro atual. Identificar linhas de modo estável, inclusive produtos repetidos. Aplicar alterações explícitas e preservar itens, local, data, embalagem e valores não mencionados. Um campo ausente ou `null` na resposta da IA não autoriza exclusão. Se o alvo não estiver claro, perguntar. Para remoção ou troca destrutiva, mostrar o efeito e pedir confirmação. Rascunho de correção não modifica o registro ativo até ser concluído. Em caso de cancelamento ou falha, manter o original intacto.
5. Corrigir quantidade preserva a base: preço unitário informado recalcula o total, total explícito da linha recalcula o unitário. Revalidar totais gerais previamente declarados. Avaliar a diferença entre “eram 3 kg” e “peguei mais 3 kg”. Não tomar adição por substituição. Nunca aplicar duas vezes a mesma atualização.

### F2 — Texto, números e estabelecimentos

- Separar texto recebido, forma de comparação e forma de exibição. Preservar o original em memória durante a análise. Normalizar Unicode, caixa, espaços repetidos, espaços não separáveis, tabulação, quebras, hífens e pontuação periférica. Preservar limites entre itens e linhas. Desconsiderar emojis decorativos na chave do local. Proteger marcas, apóstrofos, hífens significativos e números de filial.
- Reconhecer `2,5`, `2.5`, `2 , 5`, `39 , 90`, `R$1.234,56`, `500g`, `3k`, `meio quilo`, `1kg e meio` e texto grudado quando inequívoco. Tratar `o` como zero apenas em contexto numérico inequívoco. Nunca eliminar vírgulas, pontos, barras ou sinais de multiplicação indiscriminadamente. Perguntar se mais de uma leitura financeira for plausível.
- Tentar recomposição ou separação de palavras com apoio do catálogo e do contexto. Não apagar espaços globalmente. Quando houver mais de um candidato plausível, pedir confirmação.
- Normalizar nomes de locais e retirar preposições externas como `NO` em `NO ZAFFARI` quando forem parte da frase. Preservar `do`, `da`, nomes próprios, marcas e siglas reais. Comparar primeiro chaves exatas, depois variantes confirmadas e grafias próximas. Não unir lojas por mera semelhança ou abreviação, nem fundir filiais com números diferentes. Manter memória de aceites e recusas e revisão manual via `/revisar`. Não alterar retroativamente nomes históricos por regra nova sem aprovação.

### F3 — Espécie, família e descrição

- Resolver a expressão inteira antes de aceitar prefixo genérico. Procurar termos relevantes em qualquer posição. Preservar raça, marca, preparo, apresentação e qualificadores. Ex.: `Angus picanha`, `picanha angus` → descrição “picanha Angus”, família picanha, Bovinos; `Friboi picanha` mantém a marca.
- Espécie e qualificadores incompatíveis têm precedência sobre semelhança de grafia. `suinaaa` não pode acabar em Bovinos; `vegana` não autoriza classificar como carne bovina. Perguntar em caso de dúvida, inclusive para `costela temperada`, `coração temperado`, `chuleta temperada`. Preservar o preparo depois da resposta. Não memorizar espécie como padrão. Manter vazio, fraldinha, entrecot, chuleta, tulipa e demais cortes específicos separados conforme o catálogo.
- Para correções incertas, sugerir o nome completo e aprender apenas o termo confirmado, por conta. Proteger contra `coxão` → `coxa de frango`, `contra-filé filé` e sugestões que mudem espécie. Um produto desconhecido legítimo pode permanecer sem família. Não mascarar como desconhecida uma ambiguidade detectável de produto conhecido.

### F4 — Confirmações e continuidade

- Persistir o tipo da pergunta pendente, compra/linha alvo, opções e dados já extraídos. A lógica deve independer da frase exibida. Priorizar comandos locais e respostas diretas antes de consultar a Groq. `sim,`, `simm`, `SIM!!!`, `sim 👍`, `isso mesmo`, `é esse`, `não,`, `não é`, `cancelar!` e `pode cancelar` devem ter comportamento consistente para produto e local. Não tratar `sim?`, `não sei` ou frases contraditórias como consentimento inequívoco.
- Respostas compostas exigem interpretar também o complemento: `sim, mas foram 3kg`, `não, quis dizer maminha`, `não, é outro mercado`. Não descartar a correção nem ensinar o apelido rejeitado. Com nova informação, reaplicar validações e apontar apenas a próxima dúvida. Evitar repetir a mesma pergunta sem explicar alternativas.
- `/ultima` consulta os registros ativos sem eliminar o rascunho. `cancelar` encerra a pendência correspondente; `desfazer` continua protegido se há rascunho. Distinguir pergunta histórica de compra em andamento. Não misturar uma nova compra independente com rascunho pendente. Interrupção e reinício devem preservar o estado.

### F5 — Embalagens e várias lojas

- Separar quantidade comercial, unidade comercial, conteúdo por embalagem, unidade de conteúdo, preço e unidade de cotação. `3 pacotes de 500 g a R$ 12,90 cada` → 3 pacotes, 1,5 kg, R$ 38,70, R$ 12,90/pacote e R$ 25,80/kg. `1 saco de carvão de 5 kg por 20` → R$ 20/saco e R$ 4/kg. Sem peso informado, manter desconhecido. Não inferir peso por embalagem nem converter volume em massa.
- `500 g a R$ 49,90/kg` → 500/1000 × 4990 = 2495 centavos. Com cotação por pacote, multiplicar pelo número de pacotes. Com cotação por massa, usar o conteúdo total convertido para a unidade da cotação. Com preço total da linha, preservá-lo. Exibir preço por kg ou L quando disponível; evitar comparar “saco” de pesos diferentes como equivalentes.
- Admitir várias compras em uma mensagem, cada uma com loja, data, itens e total próprios. Quando a distribuição for clara, separar e retornar um resumo por local. Quando não for, perguntar a qual loja pertence o item sem perder os outros. Não aplicar o total da mensagem a cada compra. Um total conjunto serve só para conferência. Preservar vínculo entre compras originadas da mesma mensagem para correção e reentrega.

## 5. Contrato técnico e persistência

O formato abaixo especifica a informação necessária. A escolha de nomes internos é livre. Manter a fronteira entre extração, validação, persistência e apresentação.

| Dados | Contrato mínimo |
|---|---|
| Entrada | Conta e ID da mensagem somente no serviço local; data do envio, texto, recorte do contexto da própria conta para a IA. |
| Extração | Intenção, referência ao alvo quando aplicável, lista de compras, dúvidas e evidências textuais mínimas de quantidade, cotação e total. JSON Schema estrito, campos opcionais anuláveis, sem campos adicionais. Não aceitar SQL, IDs de outras contas ou operações arbitrárias do modelo. |
| Linha | Referência estável local, descrição, família opcional, espécie e qualificadores quando presentes, quantidade e unidade comerciais, conteúdo opcional por embalagem, preço em centavos, base (total da linha, por unidade comercial, por medida ou incerta), denominador quando aplicável. |
| Derivados | Quantidade total comparável e unidade, subtotal em centavos, custo por medida e sinal de aproximação. Uma única regra de cálculo para resumo, banco e relatórios. |
| Conversa | Rascunho de um conjunto de compras, pergunta tipada e alvo, revisão da compra original em correções, decisões locais pendentes. Resposta vinculada a `(conta, message_id)`. |

**Migração:** versionar o esquema e os dados serializados. O legado usa `compra` singular, `base=item|unidade|incerta`, JSON com `deny_unknown_fields`, valores de quantidade em ponto flutuante e itens ligados por posição. Ler registros antigos sem inventar conteúdo ou recalcular históricos. Preservar IDs, datas, valores, desfeitos, associações, recusas, rascunhos, sugestões e respostas. Garantir a correspondência entre itens e famílias após reordenação. Tratar colisões de chaves normalizadas como revisão pendente. Não editar o banco real ao desenvolver.

**Compatibilidade:** manter as colunas públicas de `compras_ativas` e `itens_comprados`; expor também embalagem, conteúdo, cotação, quantidade comparável e vínculo da mensagem. A consulta antiga `preço × quantidade` sozinha não cobre o novo contrato. Testar consultas e resumos contra os mesmos valores. Sem vazamento por joins entre contas.

**Entrega confiável:** validar antes de gravar; persistir estado e resposta atomicamente. Reentrega do Telegram devolve a resposta já salva sem nova inferência ou mudança. Se o envio falhar após o commit, tentar entregar a resposta persistida. Não criar lançamentos por timeout, recusa, HTTP 429, JSON inválido ou leitura inconclusiva. Preservar o estado prévio e informar como retomar. Não ensinar variantes em caso de cancelamento. Não confirmar sucesso antes do commit.

**Desempenho e privacidade:** preferir tratamento local para respostas curtas e uma chamada de extração no fluxo normal. Reutilizar o cliente HTTP. Não enviar catálogo, histórico completo, segredos ou IDs pessoais à IA; não guardar texto bruto adicional em logs. Usar dados fictícios, bases temporárias e credenciais locais protegidas. Não abrir segunda instância de polling com o token ativo. Medir o tempo local, da IA e do envio separadamente.

## 6. Decisões a alinhar antes de implementar a parte afetada

As cinco frentes foram aprovadas. Os pontos a seguir são **propostas**, não consentimentos para novas regras:

1. **Várias lojas:** propor uma gravação atômica do conjunto após sanar todas as dúvidas. `/ultima` mostra o conjunto; `desfazer` pergunta se é uma loja ou todas. Confirmar também se o limite inicial de 12 itens vale por mensagem ou por loja. Até a decisão, não permitir gravação parcial silenciosa.
2. **Reenvio pelo próprio cliente:** propor pedir confirmação para mensagem idêntica com outro ID em até 2 minutos, sem bloquear compras iguais legítimas. Definir janela e critério com o responsável. A idempotência por mesmo ID já é obrigatória.
3. **Emojis e ações sensíveis:** propor `👍` isolado para confirmação de grafia. Para apagar, desfazer várias compras ou agrupar histórico, exigir resposta textual inequívoca. Definir se uma recusa sem alternativa mantém a grafia literal ou abre uma pergunta.
4. **Alertas financeiros:** definir com o cliente se haverá limites comerciais por produto, histórico mínimo e tolerâncias. Incoerência de unidade, sinal explícito de preço e diferença de total já devem ser tratados independentemente desses limites.

## 7. Sequência e entrega na sessão futura

1. Verificar base e estado local. Rodar testes existentes. Registrar as decisões pendentes. Criar casos de regressão determinísticos com as falhas atuais antes das mudanças.
2. Implementar contrato e migração de teste, cálculo em Rust, atualizações não destrutivas e reentrega. Validar primeiro F1 e os cálculos de F5.
3. Implementar normalização e classificação, diálogo e múltiplas compras. Integrar as mudanças da IA e SQLite. Atualizar documentação, configuração de exemplo se necessário e versão do pacote **apenas na implementação**.
4. Cumprir [ACEITE.md](docs/v0.4.0/ACEITE.md), relatar cenários antes/depois, resultados locais e externos separados, métricas, limitações e testes não executados. Incluir instruções de recuperação e proposta de ativação.
5. Só após autorização: preparar backup consistente via API de backup do SQLite, conferir integridade, ensaiar restauração e migração em cópia, parar a única instância, obter backup final, migrar, verificar e iniciar uma instância. Se falhar, preservar evidências, restaurar banco e binário compatíveis e verificar integridade antes de retomar. Não descartar compras novas em rollback. Publicação e tag dependem de autorização.
