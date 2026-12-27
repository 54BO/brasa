# Brasa

Registro de compras para churrasqueiros pelo Telegram. Escreva em português o que comprou, onde e quanto pagou. O Brasa organiza os itens por loja e calcula o custo por unidade, quilo ou litro.

**v0.6.0-rc.2 · Pré-lançamento** · [Mudanças e pendências](docs/v0.6.0/README.md) · [Histórico](CHANGELOG.md) · [Guia de teste](OPERACAO.md)

> [!WARNING]
> **Teste apenas com mensagens fictícias em um banco novo.** A candidata ainda pode registrar uma compra que você pediu para ignorar. A v0.4.0 também pode deixar de ler rascunhos criados nesta versão. Mantenha os bancos separados.

## O que mudou na candidata 2

- O Brasa confere o preço por medida, o subtotal e os totais das lojas antes de salvar o conjunto.
- Uma correção como “eram 3 kg, não mais 2” deve substituir a quantidade. “Peguei mais 3 kg pelo mesmo preço” deve preservar a compra inicial e acrescentar outra linha.
- Uma resposta pode trazer preço e espécie juntos, como “foi 35 reais o quilo, de boi”. Se a conversa travar, o bot oferece exemplos e a opção de cancelar.

Nos testes simulados, os 12 fluxos críticos passaram. Na validação real com a Groq, apenas o primeiro par foi concluído. No segundo fluxo a candidata perguntou pela loja já informada. Veja [o que foi testado e por que a rodada parou](docs/v0.6.0/RESULTADOS-5.md).

## Uma compra na prática

> Peguei 3 pacotes de 500 g de pão de alho no Zaffari a 12,90 cada.

O resumo esperado é **R$ 38,70** por **1,5 kg** de pão de alho, ou **R$ 25,80/kg**. Assim dá para comparar pacotes de tamanhos diferentes.

Você pode mandar até **12 itens** em uma mensagem, inclusive de lojas diferentes. Identifique a loja de cada grupo. Se faltar um preço ou houver dúvida sobre o produto, responda na mesma conversa. O Brasa salva o conjunto inteiro em uma única transação quando as dúvidas forem resolvidas.

| Para… | Use |
| --- | --- |
| Começar uma conversa privada | `/start` |
| Conferir o último conjunto ativo, mesmo com outra compra em andamento | `/ultima` |
| Abandonar uma pendência | `/cancelar` |
| Desfazer a última compra de uma loja ou de todas | `/desfazer` |
| Decidir se dois nomes parecidos representam a mesma loja | `/revisar` |

O [catálogo regional](catalogo.txt) reconhece apelidos como “contra” para “contra-filé” e preserva detalhes como raça e preparo. As escolhas de grafia ficam associadas à conta. Use 👍 apenas para confirmar grafias. Se repetir o mesmo texto de compra em até dois minutos, o bot pode perguntar se é uma nova compra.

## Executar localmente

No Linux, instale Rust estável, Cargo, `pkg-config` e as bibliotecas de desenvolvimento do OpenSSL e SQLite ≥ 3.38 com JSON. Na raiz do projeto:

```sh
cargo test --locked
cargo build --release --locked
test -e .env || install -m 600 .env.example .env
```

1. Preencha `GROQ_API_KEY` com uma [chave Groq Free](https://console.groq.com/keys) de testes. Confira o plano e os limites da organização.
2. Execute `./target/release/brasa --terminal` com exemplos fictícios. O banco fica em memória até sair com Ctrl+D. O texto livre é enviado à Groq.
3. Para usar o Telegram, crie um bot no [BotFather](https://t.me/BotFather), configure `TELEGRAM_BOT_TOKEN` e liste em `TELEGRAM_ALLOWED_IDS` os IDs numéricos autorizados, separados por vírgula.
4. Em uma instalação nova, rode `umask 077` e depois `./target/release/brasa`. Envie `/start` em conversa privada. Mantenha uma única instância por token, sem webhook.

**Antes de abrir o bot:** confirme que o diretório de execução é exclusivo de teste e não contém um `brasa.sqlite` de outra versão. A abertura do banco pode migrar dados automaticamente. Veja [isolamento e retorno](OPERACAO.md#isolamento-e-retorno).

## Arquitetura e privacidade

- [Telegram](src/telegram.rs) recebe mensagens por *long polling* e restringe o acesso a conversas privadas de contas autorizadas.
- [Groq](src/ia.rs) interpreta texto livre com `openai/gpt-oss-120b`. O pedido pode incluir data, rascunho ou última compra. O processamento é sequencial e depende da rede e da cota disponível.
- [Rust](src/conversa.rs) conduz as confirmações e [calcula os valores](src/compra.rs). O [SQLite](src/banco.sql) mantém compras, respostas e preferências locais. Valores monetários são armazenados em centavos.

O banco `brasa.sqlite` contém dados comerciais e identificadores sem criptografia. Restrinja o acesso ao diretório e aos backups. Mantenha credenciais, conversas e dados reais fora do Git, de issues e de relatórios de teste.

## Desenvolvimento

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

Os testes externos ficam desativados por padrão e consomem cota quando executados. Consulte o [roteiro de validação local](docs/v0.6.0/README.md#como-verificar-sem-enviar-mensagens) e o [guia de testes](OPERACAO.md#testar).

O foco atual é melhorar a interpretação de preços e correções. Áudio, fotos de comprovantes, WhatsApp e painel de gestão ficam para etapas futuras.
