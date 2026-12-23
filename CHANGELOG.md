# Histórico de versões

As versões publicadas têm uma tag e uma [Release no GitHub](https://github.com/54BO/brasa/releases).

## [v0.5.1](https://github.com/54BO/brasa/releases/tag/v0.5.1) — 2026-12-22

### Compras sem preço informado

- O Brasa pede o preço quando a compra traz uma medida única e a IA abrevia a unidade no trecho de referência ou indica que falta o valor.
- A pergunta aceita preço por medida ou total. A compra permanece pendente até resolver os dados que faltam.
- Uma falha de interpretação durante uma pendência retoma a pergunta anterior e avisa que nada foi alterado.

## [v0.5.0](https://github.com/54BO/brasa/releases/tag/v0.5.0) — 2026-12-22

### Conversa contextual e conferência financeira

- Consultas ao último conjunto, respostas compostas e confirmação de mudança de loja.
- Esquema estrito e contexto limitado, com testes de transporte, falhas e isolamento.
- O banco permanece no esquema 4. Faça backup antes da atualização. [Aceite e limitações](docs/v0.5.0/RESULTADOS.md).

### Correções incorporadas do marco interno v0.4.1

- Correção por linha, verificação de preços por medida antes e depois do valor, conferência de subtotal e totais.
- [Patch reproduzível sobre a v0.4.0](docs/v0.5.0/v041.patch), sem mudança do contrato da Groq.

## [v0.4.0](https://github.com/54BO/brasa/releases/tag/v0.4.0) — 2026-12-21

### Compras em várias lojas

- Registre até 12 itens por mensagem. O conjunto é salvo em uma transação depois das confirmações.
- Consulte o conjunto com `/ultima` e desfaça uma loja ou todas com `/desfazer`.
- Confira o custo por medida de embalagens e confirme repetições do mesmo texto em até 120 segundos.

**Atualização:** a primeira abertura migra o banco e os rascunhos. Faça backup antes de iniciar. Confira os totais: correções com “não mais” podem somar quantidades e preços por kg podem ser interpretados como totais. [Resultados, limitações e recuperação](https://github.com/54BO/brasa/blob/v0.4.0/docs/v0.4.0/RESULTADOS.md).

## [v0.3.1](https://github.com/54BO/brasa/releases/tag/v0.3.1) — 2026-12-18

### Correção de nomes de cortes

- A sugestão de grafia do corte preserva qualificadores como raça, marca e preparo. Isso permite corrigir o nome sem perder a identificação do produto comprado.

## [v0.3.0](https://github.com/54BO/brasa/releases/tag/v0.3.0) — 2026-12-18

### Catálogo regional de produtos

- Produtos passam a ser agrupados por família, com reconhecimento de apelidos regionais.
- Cada conta pode confirmar grafias e manter suas próprias preferências.

## [v0.2.0](https://github.com/54BO/brasa/releases/tag/v0.2.0) — 2026-12-18

### Estabelecimentos e custo por unidade

- Use `/revisar` para decidir se estabelecimentos com nomes parecidos devem aparecer juntos ou separados.
- O resumo mostra o custo por unidade, inclusive quando a compra informa o total do item.

## [v0.1.0](https://github.com/54BO/brasa/releases/tag/v0.1.0) — 2026-12-18

### Primeiro registro de compras

- Envie compras por texto em português em uma conversa privada no Telegram.
- A aplicação em Rust usa a Groq para interpretar as mensagens e grava as compras em SQLite local.
