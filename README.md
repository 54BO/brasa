# Brasa

Registro de compras para churrasqueiros pelo Telegram. Escreva em português o que comprou, onde e quanto pagou. O Brasa organiza os itens por loja e calcula o custo por unidade, quilo ou litro.

**MVP em piloto privado** · [Versão atual](https://github.com/54BO/brasa/releases/latest) · [Histórico](CHANGELOG.md) · [Guia de operação](OPERACAO.md)

**[v0.5.1](https://github.com/54BO/brasa/releases/tag/v0.5.1)** · Você pode informar o preço em outra mensagem. Também pode perguntar “quanto ficou só a picanha?”, corrigir quantidade e preço na mesma resposta ou pedir para mudar um item de loja. Veja os [resultados da v0.5.0](docs/v0.5.0/RESULTADOS.md) e o [contrato de interpretação](docs/v0.5.0/CONTRATO.md).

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

> [!WARNING]
> **Confira quantidade, preço e total antes de usar o registro.** A v0.5.0 corrige casos de acréscimo indevido e cotação por kg. A IA ainda pode interpretar uma mensagem incorretamente. Confira `/ultima` antes de reenviar ou desfazer uma compra. [Limites da validação local](docs/v0.5.0/RESULTADOS.md).

## Executar localmente

No Linux, instale Rust estável, Cargo, `pkg-config` e as bibliotecas de desenvolvimento do OpenSSL e SQLite ≥ 3.38 com JSON. Na raiz do projeto:

```sh
cargo test --locked
cargo build --release --locked
test -e .env || install -m 600 .env.example .env
```

1. Preencha `GROQ_API_KEY` com uma [chave Groq Free](https://console.groq.com/keys). Confira a cota e habilite a retenção zero antes de usar dados reais.
2. Execute `./target/release/brasa --terminal` com exemplos fictícios. O banco fica em memória até sair com Ctrl+D. O texto livre é enviado à Groq.
3. Para usar o Telegram, crie um bot no [BotFather](https://t.me/BotFather), configure `TELEGRAM_BOT_TOKEN` e liste em `TELEGRAM_ALLOWED_IDS` os IDs numéricos autorizados, separados por vírgula.
4. Em uma instalação nova, rode `umask 077` e depois `./target/release/brasa`. Envie `/start` em conversa privada. Mantenha uma única instância por token, sem webhook.

**Atualizando um banco existente?** A primeira abertura migra o SQLite automaticamente. Faça backup consistente e ensaie a restauração antes de iniciar. Veja [migração e recuperação](docs/v0.4.0/RESULTADOS.md#ativação-e-recuperação) e [instalação como serviço](OPERACAO.md#serviço-de-usuário-no-linux).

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

Os testes externos ficam desativados por padrão e consomem cota quando executados. Consulte a [matriz de aceite](docs/v0.5.0/ACEITE.md) e o [guia de testes](OPERACAO.md#testar).

Para reproduzir o comparativo sem credenciais, execute `python3 docs/v0.5.0/validar.py` com as dependências já disponíveis no cache do Cargo. O script cria três cópias isoladas. Não execute o bot para validar o código.
