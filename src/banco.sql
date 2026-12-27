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
-- Uma dificuldade já ocorreu nesta pendência. Não guarda a mensagem.
CREATE TABLE IF NOT EXISTS dificuldades(conta INTEGER PRIMARY KEY);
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
CREATE TABLE IF NOT EXISTS familias(
 id INTEGER PRIMARY KEY, nome TEXT UNIQUE NOT NULL, categoria TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS apelidos(
 conta INTEGER NOT NULL, chave TEXT NOT NULL, familia INTEGER REFERENCES familias(id),
 PRIMARY KEY(conta,chave)
);
CREATE TABLE IF NOT EXISTS familias_itens(
 compra_id INTEGER REFERENCES compras(id), posicao INTEGER, familia INTEGER REFERENCES familias(id),
 PRIMARY KEY(compra_id,posicao)
);
CREATE INDEX IF NOT EXISTS termos_compactos ON apelidos(conta,replace(chave,' ',''));
CREATE TABLE IF NOT EXISTS sugestoes_produto(
 conta INTEGER PRIMARY KEY, termo TEXT NOT NULL, familia INTEGER NOT NULL REFERENCES familias(id)
);
CREATE TABLE IF NOT EXISTS origens(
 compra_id INTEGER PRIMARY KEY REFERENCES compras(id), grupo INTEGER NOT NULL,
 total_conjunto INTEGER, revisao INTEGER NOT NULL DEFAULT 0, mensagem_origem INTEGER
);
CREATE INDEX IF NOT EXISTS por_grupo ON origens(grupo);
INSERT OR IGNORE INTO origens(compra_id,grupo) SELECT id,id FROM compras;
CREATE TABLE IF NOT EXISTS recentes_textos(
 conta INTEGER NOT NULL, assinatura TEXT NOT NULL, envio INTEGER NOT NULL, grupo INTEGER NOT NULL,
 PRIMARY KEY(conta,assinatura)
);
DROP VIEW IF EXISTS itens_comprados;
DROP VIEW IF EXISTS compras_ativas;
CREATE VIEW compras_ativas AS
 SELECT c.id,c.conta,CASE WHEN l.nome IS NULL THEN c.dados ELSE json_set(c.dados,'$.local',l.nome) END dados,
 coalesce(o.grupo,c.id) grupo, o.total_conjunto,coalesce(o.revisao,0) revisao,c.total_centavos,o.mensagem_origem
 FROM compras c LEFT JOIN compra_local cl ON cl.compra_id=c.id
 LEFT JOIN origens o ON o.compra_id=c.id
 LEFT JOIN locais l ON l.conta=c.conta AND l.chave=cl.chave WHERE c.desfeita_em IS NULL;
CREATE VIEW itens_comprados AS
 SELECT c.id compra_id, c.conta, c.dados->>'data' data_compra, c.dados->>'local' estabelecimento,
 i.value->>'produto' produto, i.value->>'quantidade' quantidade, i.value->>'unidade' unidade,
 i.value->>'preco' preco_centavos, i.value->>'base' base,
 coalesce(i.value->>'$.calculo.subtotal',CASE i.value->>'base' WHEN 'item' THEN i.value->>'preco'
 ELSE CAST(((i.value->>'preco') * round((i.value->>'quantidade')*1000)+500)/1000 AS INTEGER)
  END) subtotal_centavos, f.id familia_id, f.nome familia, f.categoria,
 c.grupo,coalesce(i.value->>'linha',i.key+1) linha,i.value->>'conteudo' conteudo,
 i.value->>'medida' unidade_conteudo,i.value->>'cotacao' cotacao,
 i.value->>'$.calculo.comparavel' quantidade_comparavel,i.value->>'$.calculo.unidade' unidade_comparavel,
  i.value->>'$.calculo.custo' custo_centavos,i.value->>'$.calculo.aproximado' aproximado,c.mensagem_origem,
  i.value->>'$.calculo.comercial' custo_comercial_centavos,i.value->>'$.calculo.aproximado_comercial' aproximado_comercial
  FROM compras_ativas c,json_each(c.dados,'$.itens') i
  LEFT JOIN familias_itens fi ON fi.compra_id=c.id AND fi.posicao=i.key
  LEFT JOIN familias f ON f.id=fi.familia;
PRAGMA user_version=4;
