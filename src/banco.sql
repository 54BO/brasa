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
CREATE TABLE IF NOT EXISTS locais(
 conta INTEGER NOT NULL, chave TEXT NOT NULL, nome TEXT NOT NULL,
 PRIMARY KEY(conta,chave)
);
CREATE TABLE IF NOT EXISTS compra_local(
 compra_id INTEGER PRIMARY KEY REFERENCES compras(id), chave TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS distintos(
 conta INTEGER NOT NULL, a TEXT NOT NULL, b TEXT NOT NULL, PRIMARY KEY(conta,a,b)
);
CREATE TABLE IF NOT EXISTS confirmacoes(
 conta INTEGER PRIMARY KEY, origem TEXT NOT NULL, destino TEXT NOT NULL, historico INTEGER NOT NULL
);
BEGIN;
DROP VIEW IF EXISTS itens_comprados;
CREATE VIEW IF NOT EXISTS compras_ativas AS
 SELECT c.id,c.conta,CASE WHEN l.nome IS NULL THEN c.dados ELSE json_set(c.dados,'$.local',l.nome) END dados
 FROM compras c LEFT JOIN compra_local cl ON cl.compra_id=c.id
 LEFT JOIN locais l ON l.conta=c.conta AND l.chave=cl.chave WHERE c.desfeita_em IS NULL;
CREATE VIEW itens_comprados AS
 SELECT c.id compra_id, c.conta, c.dados->>'data' data_compra, c.dados->>'local' estabelecimento,
 i.value->>'produto' produto, i.value->>'quantidade' quantidade, i.value->>'unidade' unidade,
 i.value->>'preco' preco_centavos, i.value->>'base' base,
 CASE i.value->>'base' WHEN 'item' THEN i.value->>'preco'
 ELSE CAST(((i.value->>'preco') * round((i.value->>'quantidade')*1000)+500)/1000 AS INTEGER)
 END subtotal_centavos
  FROM compras_ativas c,json_each(c.dados,'$.itens') i;
COMMIT;
