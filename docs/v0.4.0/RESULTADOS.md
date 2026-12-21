# Brasa v0.4.0 — verificação em 18 e 19/12/2026

Base `32c15d2` (v0.3.1). Rust 1.100.1, SQLite local. Dados de teste fictícios. Sem acesso ao arquivo do piloto, ativação, publicação ou alteração do executável anterior. [Critérios](ACEITE.md) · [Base de comparação](Testes-Brasa-v0.3.1.md).

## Decisões confirmadas

- Até 12 itens por conjunto. Salvar todas as lojas em uma transação depois de resolver as dúvidas. `/ultima` mostra o conjunto ativo; `desfazer` permite selecionar uma loja ou todas.
- Mesmo ID por conta recupera a resposta. Para uma nova compra com outro ID e o mesmo texto, ignorando espaços nas pontas, perguntar se é outra compra até 120 s do envio original. Comparação por assinatura local, sujeita a colisão; a pergunta não elimina automaticamente qualquer compra.
- `👍` isolado confirma apenas grafia. Exigir texto nas ações sensíveis. Recusa simples mantém o literal. Aprender quando concluir a compra. Sem limites comerciais por família.
- Groq Free, só entradas fictícias: até 31 chamadas iniciais e mais 33 autorizadas para diagnóstico e reavaliação. Nenhum teste no bot ativo.

## Execução local

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked --target-dir target/v040
cargo test --release --locked --target-dir target/v040 -- catalogo_5721 reentregas_1800 --test-threads=1 --nocapture
```

Passaram formatação, Clippy, suíte padrão (37 passaram, zero falhas, dois ignorados) e build. A suíte padrão ignora a matriz de rede e a sequência externa antiga de oito mensagens. Os testes antigos passaram na base (16). O cenário `especies_multiplas_e_correcao` agora exige identificação do alvo e confirmação para trocar a costela por paleta e verifica que o coração continua registrado. A expectativa anterior removia uma linha implicitamente. As simulações alimentam o serviço com texto e extração; a rede local simulada confere também o contrato HTTP.

| IDs | Testes locais | Resultado |
|---|---|---|
| M01–M05, M09–M11, M13–M15, M20, R05–R06 | `matriz_m01_r07`, `groq_unidade_fora_do_campo` | Conferidos totais, formatação, datas, intenção negativa e futura. |
| M06, M12, M21, M24 | `matriz_m01_r07`, `m06_e_p02_aprendizado`, `p03_preparo` | Vazio confirmado; proposta de Nacional só com histórico; família suína, preparo e recomposição. |
| M07, M08, M23, R01–R04, F01–F02 | `matriz_m01_r07`, `f02_cotacao` | 22.450, 3.870, 3.500 e 2.495 centavos nos casos correspondentes. R03 sem peso. Em v0.3.1, F02 reproduziu 2.495.000 centavos. |
| M16–M19, M25–M26 | `matriz_m01_r07`, `m25_m26_s01_s02` | Correção e acréscimo até 18.000 centavos; duas lojas somando 12.300; pergunta sobre vínculo, cancelamento e desfazer. |
| M22, R07 | `matriz_m01_r07` | Pendente antes da resposta; 8.000 para “tudo”, 16.000 para “o quilo”. |
| F03–F04 | `f03_correcao_parcial`, `f03_alvos_reordenados_e_pendentes`, `d04_f04_s03` | Duas linhas, 13.400 centavos; na base restavam 6.700. Total fixo e cotação preservados. |
| F05–F07 | `f05_f06_f07`, `calculos_14784`, `valores_invalidos_e_ia_indisponivel` | Diferença de R$ 10 bloqueia; correção de item ou total resolve; embalagens, precisão, escala e limites. |
| P01–P04, L01–L02 | `p01_p02`, `especies_multiplas_e_correcao`, `d01_d02_d03_p04_l01`, `revisao_de_legado_preserva_originais`, `s04_restauracao_migracao_reinicio` | Marca e espécie, perguntas independentes, filiais, revisão e isolamento. |
| D01–D04, S01 | `d01_d02_d03_p04_l01`, `d04_virada_s01_janela`, `reentregas_1800` | Confirmações e complementos, virada do dia, limite de 120 s, 120 contas × 5 operações × 3 reentregas sem efeitos extras. |
| S02–S03 | `m25_m26_s01_s02`, `s02_http_sem_mutacao`, `telegram_e_groq_http_simulados`, `d04_f04_s03` | Falha na segunda inserção reverte a primeira. HTTP 429, JSON inválido/incompleto, truncamento, timeout injetado; reentrega após HTTP 503 sem nova inferência. Chat, remetente e mídia filtrados. |
| S04 | `s04_restauracao_migracao_reinicio` | Banco v0.3.1 sintético, backup e restauração pela API SQLite. Interrupção induzida na atualização do rascunho deixou versão 0. Duas aberturas seguintes: integridade `ok`, zero violações de referência. |

S04: duas compras de 9.000 centavos (uma ativa, uma desfeita), dois rascunhos de contas distintas, sugestões de local e produto, revisão em terceira conta, resposta antiga, apelido aceito e recusado e par distinto. IDs, JSON e valores históricos permanecem; as pendências foram retomadas. O esquema passa a `user_version=4`. O legado mantém o cálculo anterior na view quando o JSON não contém subtotal materializado. A migração não recalcula nem regrava as compras. `/revisar` inclui grafias históricas distintas que coincidem na nova normalização.

### Volume e desempenho

Referência independente de cálculo: `(milésimos × centavos + 500) / 1000` com divisão inteira para unidade; preço original para item. As 14.553 combinações positivas conferiram no resumo, na compra e na view; 231 arredondadas a zero foram bloqueadas, como na base. As conversões por embalagem têm testes separados.

Em release, 600 operações com SQLite em memória, extrator simulado e sem Telegram: p50 196 µs, p95 368 µs, zero falhas. Cada conta executou três extrações simuladas e dois comandos locais. As reentregas são verificadas fora desse tempo. Binário anterior 2.273.408 bytes; v0.4.0 2.583.520 bytes (+13,6%). Bibliotecas dinâmicas e memória de execução não foram medidas.

### Catálogo

[508 chaves congeladas](chaves-031.txt) e [revisão individual das 33 mudanças de categoria](revisao-categorias.md). A ordem das colunas acompanha o teste `catalogo_5721`.

| Grupo | Original | Outra | Sem família | Proposta correta | Indevida | Esclarecer |
|---|---:|---:|---:|---:|---:|---:|
| Controle | 508 | 0 | 0 | 0 | 0 | 0 |
| Maiúsculas | 508 | 0 | 0 | 0 | 0 | 0 |
| Alternadas | 508 | 0 | 0 | 0 | 0 | 0 |
| Espaços | 508 | 0 | 0 | 0 | 0 | 0 |
| Hífens | 322 | 0 | 0 | 0 | 0 | 0 |
| Exclamações | 508 | 0 | 0 | 0 | 0 | 0 |
| Vírgula | 508 | 0 | 0 | 0 | 0 | 0 |
| Marca | 508 | 0 | 0 | 0 | 0 | 0 |
| Sem espaços | 322 | 0 | 0 | 0 | 0 | 0 |
| Espaço central | 508 | 0 | 0 | 0 | 0 | 0 |
| Omissão | 105 | 2 | 15 | 380 | 0 | 6 |
| Inversão | 174 | 0 | 3 | 324 | 0 | 4 |
| **v0.4.0** | **4.987** | **2** | **18** | **704** | **0** | **10** |
| v0.3.1 | 3.158 | 154 | 1.174 | 1.213 | 22 | 0 |

Perguntas evitáveis por pontuação periférica: 424 → 0. Propostas indevidas: 22 → 0. Não se pressupõe que toda confirmação seja evitável. As duas colisões remanescentes são `paio` e `pato` reduzidos a `pao`, chave legítima de pão. A distribuição artificial não estima o uso real.

## Groq Free, sem Telegram

Tempos de parede por mensagem, sem o intervalo entre requisições. Percentis por posto mais próximo, com `ceil(p × n)`. A média de 1,50 s da primeira rodada da v0.3.1 não serve de referência para p95.

Na primeira passagem de desenvolvimento (31 chamadas, 67.851 tokens, p50 2.697 ms, p95 5.327 ms), houve seis registros diretos corretos (M07, M08, R01–R04), duas recusas adequadas (M14–M15), 21 recusas genéricas, M17 sem alvo após falha de M16 e M23 indevidamente separado em dois registros com valores corretos. Nenhuma falha HTTP. A matriz simulada não revelou a confusão entre os campos de medida e de unidade.

Diagnóstico adicional M01 e M19: 2 chamadas, 4.426 tokens. A unidade `kg` foi devolvida em `medida` sem embalagem; M19 também omitiu preços presentes nos trechos. Mudanças: `unidade_conteudo` na extração, instruções mais precisas, esforço de raciocínio baixo, reconciliação pelas medidas literais e preços explícitos, união de linhas de mesma loja/data. Regressão `groq_unidade_fora_do_campo`.

### Segunda passagem e reprodução local

31 chamadas, uma por mensagem, 44.281 tokens. IA p50 835 ms e p95 1.162 ms. Serviço em modo de teste, incluindo IA, consulta e impressão das extrações, sem Telegram: p50 840 ms, p95 1.166 ms. **Total das três execuções: 64 chamadas e 116.558 tokens**, sem falha HTTP, recarga ou troca de plano.

| Resultado observado com o provedor | IDs | Contagem |
|---|---|---:|
| Registro ou correção direta correta | M01, M05, M08–M11, M13, M16–M17, M20, M24, R01–R04, R06 | 16 |
| Pergunta pertinente | M06, M12, M21–M22, R07 | 5 |
| Negação ou plano respeitado | M14–M15 | 2 |
| Pergunta evitável | M02, M18 | 2 |
| Extração incompatível bloqueada | M03, M04, M07, M19, M23, R05 | 6 |
| Registro incorreto ou falha de transporte | — | 0 |

As oito falhas de experiência motivaram os ajustes locais abaixo:

- M02–M04, M07 e M23: preço omitido ou subtotal entregue no campo da cotação. O Rust identifica uma cotação explícita única e mantém as verificações de conflito. M04 também recupera o produto quando houver um único campo inequívoco de catálogo separado por vírgulas.
- M18: `completar` sem rascunho para adição explícita com o mesmo preço e alvo inequívoco. M19: trechos perderam a preposição e o nome da loja entre produto e preço. O serviço confere a sequência no texto original. R05: total repetido de linha única sem evidência de uma soma independente.

`reproducao_groq_31` reaplica as [extrações fictícias da segunda passagem](extracoes-groq.json), reconstruídas a partir dos campos desserializados, às mensagens originais. As 31 passaram em debug e release com as respostas de continuação simuladas. Este é um teste de regressão local. A medição externa segue sendo **23/31** com comportamento esperado na segunda passagem. Não houve nova rodada de rede após esses ajustes. A variação entre M10 e R05 mostra por que um único acerto não garante estabilidade.

**Limites e recomendação:** manter o piloto atual até revalidar a versão final com extrações novas e fazer o ensaio operacional autorizado. O teste antigo de oito mensagens não foi enviado à rede. A meta de p95 em 30 mensagens via Telegram e a latência no aparelho continuam pendentes. O teste HTTP simula a reentrega e o timeout é injetado; não houve queda real de conexão ou interrupção física de energia. A restauração foi ensaiada apenas em dados sintéticos. Nomes ambíguos, correções compostas fora das formas locais e trechos incompletos ainda podem exigir reformulação. Os testes não estabelecem precisão para conversas livres.

## Revisão posterior · 21/12/2026

O MVP foi aprovado para piloto com ressalvas. O ensaio isolado de migração e reabertura e a comparação após a ativação passaram. A validação de ponta a ponta pelo Telegram segue pendente.

Na revisão com extrações simuladas, “corrige, eram 3 kg de picanha por 80 o kg, não mais 2” somou as quantidades e registrou R$ 400 em vez de R$ 240. Com 2 kg e “preço por kg 80 reais”, a cotação pôde virar total de R$ 80 em vez de R$ 160. Informar preço unitário e total juntos também pode provocar rejeição. Confira o resumo e prefira desfazer e reenviar uma compra incorreta.

## Ativação e recuperação

1. Exigir autorização específica, janela de manutenção, espaço e diretório privado (`umask 077`). Guardar versão anterior, permissões e configuração. Não publicar ou criar tag automaticamente.
2. Com a API de backup do SQLite (por exemplo, `.backup` do cliente `sqlite3`), tirar cópia consistente. Nunca copiar só o arquivo principal de uma base WAL ativa. Rodar `PRAGMA integrity_check` e `PRAGMA foreign_key_check`, registrar versões, contagens, totais e pendências por conta em ambiente protegido.
3. Restaurar a cópia em outro caminho e ensaiar a migração sem polling, usando o mesmo `conversa::abrir` em ambiente isolado. Conferir as duas views, famílias, originais, desfeitas, respostas, pendências e reabertura. Não enviar histórico à Groq.
4. Só depois de aprovado o ensaio, parar a instância única, repetir o backup final e as verificações. Migrar, comparar resultados e iniciar uma única instância do novo binário. Medir 30 mensagens fictícias sem fila com autorização de Telegram, incluindo p50, p95, falhas e latência percebida.
5. Em falha, interromper o consumo, preservar banco, WAL e evidências protegidas. Se houve novas gravações, reconciliá-las com o responsável antes de retomar; restaurar diretamente o backup anterior perderia essas compras. Restaurar em caminho limpo, validar integridade, referências e totais, usar o binário compatível e conferir uma única instância. Não abrir o esquema novo com o binário antigo.
