# Brasa · Guia de operação

Pré-lançamento v0.6.0-rc.2. [Notas e restrições](docs/v0.6.0/README.md) · [Validação e recuperação](docs/v0.6.0/RESULTADOS-5.md) · [Marco anterior](SPEC-v0.4.0.md).

## Isolamento e retorno

**Use uma cópia limpa em diretório exclusivo, com dados fictícios.** O SQLite fica no diretório de execução. Use um token de bot de teste e um único processo por token. O terminal usa banco em memória, mas envia texto livre à Groq.

1. Preserve a instalação da v0.4.0, com o banco e o binário correspondentes. A candidata pode migrar o esquema e os rascunhos ao abrir um banco.
2. Para encerrar o teste, interrompa os envios, resolva as mensagens pendentes no ambiente correto e pare a instância de teste. Mantenha os arquivos de teste separados.
3. Se a versão anterior tiver sido suspensa, confira o executável, o diretório e a configuração originais antes de reiniciá-la. Nunca abra o banco da candidata com a v0.4.0: `Escolher` pode bloquear até `/ultima` e `/cancelar`. O `user_version=4` comum às duas versões não assegura compatibilidade.
4. Não restaure uma cópia antiga sobre registros posteriores. Se misturou as bases, pare as escritas e planeje a reconciliação antes de retomar.

## Testar

No Linux, use Rust estável recente (testado com 1.100.1), Cargo, pkg-config e bibliotecas de desenvolvimento do OpenSSL e SQLite ≥ 3.38 com JSON. Execute na pasta do projeto:

```sh
git clone --branch v0.6.0-rc.2 https://github.com/54BO/brasa.git brasa-teste-rc2
cd brasa-teste-rc2
cargo test --locked
cargo build --locked --release --target-dir target/v060-rc2
```

Crie o `.env` com `install -m 600 .env.example .env` **apenas se ainda não existir**. Variáveis do processo têm prioridade. Não compartilhe as chaves.

1. Crie uma [chave Groq](https://console.groq.com/keys) em conta Free. Confira a [cota](https://console.groq.com/settings/limits) e as configurações de retenção de dados. Preencha `GROQ_API_KEY`. Use apenas compras fictícias nesta candidata.
2. Rode `./target/v060-rc2/release/brasa --terminal`. Cada linha simula uma mensagem e mostra o tempo de processamento. O banco em memória desaparece ao sair com Ctrl+D. Os textos livres vão à Groq.
3. Apenas com autorização e cota Free: `cargo test --locked matriz_real -- --ignored --nocapture` envia até 31 mensagens fictícias à Groq sem Telegram, com intervalo de 18 s, uma tentativa por mensagem. `BRASA_DIAGNOSTICO=1` restringe a M01 e M19. A saída inclui os dados fictícios extraídos, resumos e linhas para conferir com [ACEITE.md](docs/v0.4.0/ACEITE.md); o término do teste não atesta a interpretação. `portugues_real` continua disponível à parte, com oito mensagens. Não execute as duas suítes externas em paralelo.
4. Para Telegram, use `/newbot` no [BotFather](https://t.me/BotFather). Coloque o token em `TELEGRAM_BOT_TOKEN`. Preencha `TELEGRAM_ALLOWED_IDS` com IDs numéricos positivos separados por vírgula, sem `@`. Para descobrir o seu ID, envie uma mensagem privada ao bot novo, com o processo parado, e consulte `getUpdates` pelo terminal:

```sh
read -rsp 'Token Telegram: ' token
curl -sS --config - <<<"url = \"https://api.telegram.org/bot${token}/getUpdates\"" | python3 -c 'import sys,json; print([(m["from"]["id"],m["from"].get("username")) for u in json.load(sys.stdin)["result"] if (m:=u.get("message")) and m["chat"]["type"]=="private"])'
unset token
```

Confirme a identidade de cada conta antes de liberar. Atualizações pendentes podem ser processadas ao iniciar. Use um bot exclusivo, sem webhook ou segundo processo de polling.

```sh
umask 077
./target/v060-rc2/release/brasa
```

Abra a conversa privada e envie `/start`. Ctrl+C encerra. O bot precisa continuar rodando e ter internet. Mensagens editadas não são processadas; envie a correção em nova mensagem.

### Serviço de usuário no Linux

O [serviço systemd existente](deploy/brasa.service) aponta para a instalação da v0.4.0. Preserve-o e nunca grave a candidata sobre o executável antigo. Para testar esta versão em primeiro plano, use os comandos acima. Se precisar de um serviço de testes, use unidade própria, diretório privado novo, `UMask=0077`, token exclusivo e caminhos absolutos para o executável e o diretório de trabalho. Confira o processo e o diretório antes de enviar mensagens.

## Como conversar

- “Peguei 3 pacotes de 500 g de pão de alho no Zaffari a 12,90 cada.” O resumo mostra R$ 38,70, 1,5 kg e R$ 25,80/kg. Se informar só “2 kg de picanha 80”, responda “tudo” ou “o quilo”. Para dois itens com um total conjunto, informe os preços na ordem, por exemplo “90 e 30”.
- Pode enviar até 12 itens no conjunto. Inclua o nome da loja em cada parte. Se houver uma dúvida, o conjunto aguarda a resposta. `/ultima` consulta o último conjunto ativo mesmo durante uma pendência.
- Para corrigir, indique a loja e o item: “no Nacional eram 3 kg de alcatra”. Se for acréscimo, diga “mais”. Uma troca ou remoção exige confirmação. `/cancelar` abandona a pendência. `/desfazer` marca a última compra como desfeita; com várias lojas, escolha uma ou responda “todas”.
- `👍` sozinho confirma grafia. Para ações sensíveis responda por texto. Ao recusar uma grafia sem indicar alternativa, fica a forma literal. A escolha só é aprendida quando a compra é concluída.
- Consulte `/ultima` se a conexão cair. Uma mensagem repetida com o mesmo ID recupera a resposta anterior. Repetição literal de uma nova compra em até dois minutos com outro ID pede confirmação. Depois disso pode gerar outro registro.

## Catálogo de produtos

O [catálogo inicial](catalogo.txt) é carregado no SQLite ao iniciar. Cada linha contém `categoria|família|apelido|outro apelido`. A conta 0 reserva os termos comuns; as decisões de cada usuário ficam em sua própria conta. O bot consulta as tabelas `familias` e `apelidos` localmente. Nenhuma lista de produtos precisa ser enviada à Groq. Para incluir termos comuns novos no arquivo, compile e reinicie. Alterar ou remover termos já importados exige migração.

Ex.: `contra` vira `contra-filé`, `Angus picanha` vira `picanha Angus` na família `picanha`. A busca considera a expressão inteira e preserva qualificadores. Grafias próximas podem pedir `sim` ou `não`. Para `costela temperada`, informe depois `de boi`, `de porco` ou a espécie correta. Essa escolha vale para o item atual. Itens fora do catálogo continuam aceitos, com família vazia se não houver correspondência.

Para conferir os agrupamentos de uma conta, use parâmetros no SQLite:

```sql
SELECT categoria, familia, produto, unidade, conteudo, unidade_conteudo,
       sum(quantidade), sum(subtotal_centavos)
FROM itens_comprados WHERE conta = :conta
GROUP BY categoria, familia_id, produto, unidade, conteudo, unidade_conteudo;
```

Há variações regionais, inclusive em [vazio e fraldinha](https://www.jornalminuano.com.br/noticia/2022/10/01/vazio-uma-das-melhores-carnes-para-churrasco) e [nomes das partes da asa](https://www.seara.com.br/materia/coxinha-da-asa-meio-da-asa-e-outros-cortes-de-frango-para-investir-em-um-churrasco-gourmet/). Por prudência, vazio e fraldinha ficam em famílias diferentes, assim como tulipa, meio da asa e coxinha da asa. O catálogo é uma convenção comercial inicial, sujeita à revisão do churrasqueiro.

## Dados

Desde a v0.2.0, `/revisar` mostra um par de estabelecimentos parecidos por vez. Responda `sim` para agrupar sob o nome indicado, `não` para manter separados ou `cancelar` para adiar. Repita o comando para outros pares. A revisão é por conta, sem envio à IA. Em novas compras, a pergunta sobre um nome parecido aparece depois que os demais campos estiverem completos. A decisão fica registrada. A comparação ignora caixa, espaços repetidos e acentuação; grafias realmente diferentes exigem confirmação para agrupar. Números de filial diferentes não geram sugestões.

Os resumos mostram o custo por unidade, inclusive quando o cliente informou apenas o total da linha. `≈` indica arredondamento. O total original permanece no banco. Gramas e mililitros são apresentados com preço por kg e litro.

Use `subtotal_centavos` para somas. `base` distingue `item`, `unidade` comercial e `medida` com `cotacao`. Nas linhas novas, `quantidade_comparavel`, `unidade_comparavel`, `custo_centavos` e `aproximado` vêm do cálculo em Rust; `custo_comercial_centavos` é por unidade de compra. O histórico sem esses dados conserva campos adicionais nulos. `grupo` une as compras e `mensagem_origem` identifica o primeiro envio na conta. `linha` é uma referência dentro da compra. Não some medidas incompatíveis ou compare sacos de conteúdo desconhecido como se tivessem o mesmo peso.

O SQLite guarda ainda uma assinatura do texto por conta e o instante de envio para detectar repetições. A limpeza ocorre na próxima compra fora da janela. A assinatura não é criptografia. Restrinja o acesso como para o restante do banco.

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
