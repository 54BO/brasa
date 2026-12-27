# Histórico de versões

As [releases no GitHub](https://github.com/54BO/brasa/releases) identificam os cortes publicados. Esta candidata parte da árvore restaurada da v0.4.0. As tags históricas [v0.5.0](https://github.com/54BO/brasa/releases/tag/v0.5.0) e [v0.5.1](https://github.com/54BO/brasa/releases/tag/v0.5.1) permanecem disponíveis para comparação.

## [v0.6.0-rc.2](https://github.com/54BO/brasa/releases/tag/v0.6.0-rc.2) — 2026-12-27

**Pré-lançamento para testes com dados fictícios e SQLite separado.**

- Conferência de preços por kg, subtotais, totais por loja e do conjunto. Correções e acréscimos recebem tratamentos distintos.
- Continuação de compras com respostas compostas, recuperação de quantidades decimais e preservação de perguntas pendentes. Exemplos e `/cancelar` após dificuldades sem progresso.
- Consultas ao último conjunto e prévia antes de trocar, remover ou mover itens entre lojas. Uma nova alteração pode exigir outra confirmação.
- Proteções de reentrega e revisão, testes de falha da IA e recuperação. Retry automático do cliente HTTP desativado.
- **Em aberto:** ordens de descarte ignoradas, recusa de “Mercado Mais”, perda da loja em F02, perguntas genéricas e incompatibilidade de rascunhos no retorno à v0.4.0.

[Alterações, limites e próximos passos](docs/v0.6.0/README.md) · [Resultados dos testes](docs/v0.6.0/RESULTADOS-5.md)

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
