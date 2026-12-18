PRAGMA journal_mode=WAL;
CREATE TABLE IF NOT EXISTS compras (
 id INTEGER PRIMARY KEY,
 conta INTEGER NOT NULL,
 dados TEXT NOT NULL CHECK(json_valid(dados)),
 total_centavos INTEGER NOT NULL CHECK(total_centavos>0),
 criada_em TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
 desfeita_em TEXT
);
CREATE INDEX IF NOT EXISTS recentes ON compras(conta,id) WHERE desfeita_em IS NULL;
CREATE TABLE IF NOT EXISTS rascunhos (
 conta INTEGER PRIMARY KEY, dados TEXT NOT NULL, pergunta TEXT NOT NULL,
 alvo INTEGER REFERENCES compras(id)
);
CREATE TABLE IF NOT EXISTS respostas (
 conta INTEGER NOT NULL, mensagem INTEGER NOT NULL, texto TEXT NOT NULL,
 PRIMARY KEY(conta,mensagem)
);
CREATE VIEW IF NOT EXISTS itens_comprados AS
 SELECT c.id compra_id, c.conta, c.dados->>'data' data_compra, c.dados->>'local' estabelecimento,
 i.value->>'produto' produto, i.value->>'quantidade' quantidade, i.value->>'unidade' unidade,
 i.value->>'preco' preco_centavos, i.value->>'base' base,
 CASE i.value->>'base' WHEN 'item' THEN i.value->>'preco'
 ELSE CAST(((i.value->>'preco') * round((i.value->>'quantidade')*1000)+500)/1000 AS INTEGER)
 END subtotal_centavos
 FROM compras c,json_each(c.dados,'$.itens') i WHERE c.desfeita_em IS NULL;
