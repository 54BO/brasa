# Brasa • compras por texto

Piloto em Rust para Telegram. [Especificação independente do marco](SPEC.md).

## Testar

No Linux, use Rust estável recente (testado com 1.100.1), Cargo, pkg-config e bibliotecas de desenvolvimento do OpenSSL e SQLite ≥ 3.38 com JSON. Execute na pasta do projeto:

```sh
cd ~/Projects/brasa
cargo test --locked
cargo build --locked --release
```

O arquivo `.env` local já foi preparado. Em outro ambiente, crie-o com `install -m 600 .env.example .env` **apenas se ainda não existir**. Variáveis do processo têm prioridade. Não compartilhe as chaves.

1. Crie uma [chave Groq](https://console.groq.com/keys) em conta Free. Confira a [cota](https://console.groq.com/settings/limits) e habilite Zero Data Retention nos controles de dados antes de usar compras reais. Preencha `GROQ_API_KEY`.
2. Rode `./target/release/brasa --terminal`. Cada linha simula uma mensagem e mostra o tempo de processamento. O banco em memória desaparece ao sair com Ctrl+D. Os textos livres vão à Groq.
3. Opcional: `cargo test --locked portugues_real -- --ignored --nocapture` envia oito mensagens fictícias à Groq, sem Telegram. O teste espaça as mensagens em 14 s para respeitar a cota. Se a Groq retornar `json_validate_failed`, o cliente tenta mais uma vez. Compara acumulados e exibe as respostas para revisão de nomes, datas, unidades e locais.
4. Para Telegram, use `/newbot` no [BotFather](https://t.me/BotFather). Coloque o token em `TELEGRAM_BOT_TOKEN`. Preencha `TELEGRAM_ALLOWED_IDS` com IDs numéricos positivos separados por vírgula, sem `@`. Para descobrir o seu ID, envie uma mensagem privada ao bot novo, com o processo parado, e consulte `getUpdates` pelo terminal:

```sh
read -rsp 'Token Telegram: ' token
curl -sS --config - <<<"url = \"https://api.telegram.org/bot${token}/getUpdates\"" | python3 -c 'import sys,json; print([(m["from"]["id"],m["from"].get("username")) for u in json.load(sys.stdin)["result"] if (m:=u.get("message")) and m["chat"]["type"]=="private"])'
unset token
```

Confirme a identidade de cada conta antes de liberar. Atualizações pendentes podem ser processadas ao iniciar. Use um bot exclusivo, sem webhook ou segundo processo de polling.

```sh
umask 077
./target/release/brasa
```

Abra a conversa privada e envie `/start`. Ctrl+C encerra. O bot precisa continuar rodando e ter internet. Mensagens editadas não são processadas; envie a correção em nova mensagem. `cancelar` descarta o rascunho, `desfazer` remove a última compra ativa, `/ultima` mostra seu resumo. Se faltar resposta, consulte `/ultima` antes de reenviar uma compra: duas mensagens distintas podem registrar duas compras.

## Catálogo de produtos (v0.3.0)

O [catálogo inicial](catalogo.txt) é carregado no SQLite ao iniciar. Cada linha contém `categoria|família|apelido|outro apelido`. A conta 0 reserva os termos comuns; as decisões de cada usuário ficam em sua própria conta. O bot consulta as tabelas `familias` e `apelidos` localmente. Nenhuma lista de produtos precisa ser enviada à Groq. Para incluir termos comuns novos no arquivo, compile e reinicie. Alterar ou remover termos já importados exige migração.

Ex.: `contra` vira `contra-filé`, `picanha Angus` mantém a descrição e pertence à família `picanha`. Quando a descrição começa por uma família reconhecida, o bot preserva o complemento. Grafias muito próximas podem pedir `sim` ou `não`. Se disser apenas `costela`, informe depois `de boi`, `de porco` ou a espécie correta. Essa escolha vale para o item atual. Itens fora do catálogo continuam aceitos, com família vazia se não houver correspondência.

Para conferir os agrupamentos de uma conta, use parâmetros no SQLite:

```sql
SELECT categoria, familia, produto, unidade, sum(quantidade), sum(subtotal_centavos)
FROM itens_comprados WHERE conta = :conta
GROUP BY categoria, familia_id, produto, unidade;
```

Há variações regionais, inclusive em [vazio e fraldinha](https://www.jornalminuano.com.br/noticia/2022/10/01/vazio-uma-das-melhores-carnes-para-churrasco) e [nomes das partes da asa](https://www.seara.com.br/materia/coxinha-da-asa-meio-da-asa-e-outros-cortes-de-frango-para-investir-em-um-churrasco-gourmet/). Por prudência, vazio e fraldinha ficam em famílias diferentes, assim como tulipa, meio da asa e coxinha da asa. O catálogo é uma convenção comercial inicial, sujeita à revisão do churrasqueiro.

## Dados

Desde a v0.2.0, `/revisar` mostra um par de estabelecimentos parecidos por vez. Responda `sim` para agrupar sob o nome indicado, `não` para manter separados ou `cancelar` para adiar. Repita o comando para outros pares. A revisão é por conta, sem envio à IA. Em novas compras, a pergunta sobre um nome parecido aparece depois que os demais campos estiverem completos. A decisão fica registrada. A comparação ignora caixa, espaços repetidos e acentuação; grafias realmente diferentes exigem confirmação para agrupar. Números de filial diferentes não geram sugestões.

Os resumos mostram o custo por unidade, inclusive quando o cliente informou apenas o total da linha. `≈` indica arredondamento. O total original permanece no banco. Gramas e mililitros são apresentados com preço por kg e litro.

O arquivo local `brasa.sqlite` contém dados comerciais sem criptografia, IDs, rascunhos e respostas. Restrinja o diretório e os backups. Para consultar localmente:

```sh
sqlite3 -header -column brasa.sqlite 'SELECT * FROM itens_comprados;'
```

A consulta administrativa vê **todas** as contas. Um dashboard futuro deve autenticar e filtrar por conta no servidor. Consulte `compras_ativas` e `itens_comprados` para nomes revisados; o agrupamento preserva o JSON original em `compras`. O bot não grava o texto bruto como histórico; perguntas e resumos podem reproduzir partes dele. Não há expurgo automático. Telegram recebe as mensagens; a Groq recebe o texto livre, a data e, quando disponível, o rascunho com a pergunta anterior ou a última compra. IDs da plataforma e nomes de perfil ficam fora do pedido à IA.

## Escolhas e pesquisa

- [Teloxide](https://github.com/teloxide/teloxide) oferece diálogos, polling e webhooks. [async-openai](https://github.com/64bit/async-openai) suporta provedores compatíveis. Para este piloto, um único cliente HTTP reutilizável (`reqwest`) atende os quatro métodos da [Bot API](https://core.telegram.org/bots/api#getupdates) e uma chamada de extração. Polling longo dispensa domínio e porta pública. A persistência usa [rusqlite](https://github.com/rusqlite/rusqlite).
- [Groq Structured Outputs](https://console.groq.com/docs/structured-outputs): GPT-OSS 120B aceita esquema estrito. No piloto, o 120B concluiu a sequência de oito mensagens em que o 20B perdeu o contexto dos preços de dois itens. [Limites públicos](https://console.groq.com/docs/rate-limits) consultados: 10 requisições/min, 100/dia, 8 mil tokens/min e 200 mil/dia, sujeitos a mudança e à conta. Não há troca automática de provedor ou plano. A chave deve permanecer em organização gratuita. Consulte a [política de dados](https://console.groq.com/docs/your-data).
- A [faixa gratuita do Gemini](https://ai.google.dev/gemini-api/docs/pricing) prevê uso de conteúdo para melhoria de produtos. Preferimos a opção de retenção zero da Groq. Modelos locais exigiriam avaliar hardware e memória separadamente.

O tamanho do executável exclui bibliotecas dinâmicas e memória em uso. O processamento é sequencial neste piloto: uma chamada lenta pode atrasar outras contas. A saída estruturada restringe o formato; a IA ainda pode errar intenção, preços, itens e correções. Valide com dados fictícios primeiro.
