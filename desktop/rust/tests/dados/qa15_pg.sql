CREATE SCHEMA outro;
CREATE TYPE outro.moeda AS ENUM ('BRL','USD');
CREATE DOMAIN d_pos AS integer CHECK (VALUE > 0);
CREATE DOMAIN d_pos_pequeno AS d_pos CHECK (VALUE < 1000);
CREATE TYPE cor AS ENUM ('azul','Azul','verde claro','');
CREATE TYPE ponto AS (x numeric(8,2), y numeric(8,2));
CREATE TYPE caixa AS (canto ponto, rotulo text);
CREATE SEQUENCE seq_comp START 100 INCREMENT 5;
CREATE TABLE "  espaco" (id int PRIMARY KEY, "café" text, "café" text);
CREATE TABLE pessoa (
  id bigint GENERATED ALWAYS AS IDENTITY (START WITH 50 INCREMENT BY 10 MAXVALUE 99999 CACHE 3) PRIMARY KEY,
  nome varchar(80) NOT NULL,
  chefe_id bigint REFERENCES pessoa(id) DEFERRABLE INITIALLY DEFERRED,
  depto_id int,
  idade d_pos_pequeno,
  cores cor[] DEFAULT '{azul}',
  forma caixa,
  moeda outro.moeda DEFAULT 'BRL',
  cod int DEFAULT nextval('seq_comp'),
  CONSTRAINT nome_ck CHECK (length(nome) > 1) NOT VALID
);
CREATE TABLE depto (id int PRIMARY KEY, gerente_id bigint REFERENCES pessoa(id), cod int DEFAULT nextval('seq_comp'));
ALTER TABLE pessoa ADD CONSTRAINT pessoa_depto_fk FOREIGN KEY (depto_id) REFERENCES depto(id) DEFERRABLE INITIALLY DEFERRED;
CREATE TABLE ha (a int);
CREATE TABLE hb (b int);
CREATE TABLE hc (c int) INHERITS (ha, hb);
CREATE UNLOGGED TABLE cache_u (k text PRIMARY KEY, v jsonb);
CREATE INDEX pessoa_nome_idx ON pessoa (nome text_pattern_ops DESC NULLS FIRST, idade NULLS FIRST);
CREATE UNIQUE INDEX pessoa_cod_uq ON pessoa (cod DESC);
