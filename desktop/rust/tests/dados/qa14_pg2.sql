-- QA r14: colisão de nomes entre schemas, schema com nome hostil, nomes de 63 bytes que colidem
CREATE TABLE sentinela (id int PRIMARY KEY); INSERT INTO sentinela VALUES (1),(2),(3);
CREATE SCHEMA "user";
CREATE SCHEMA "s""; DROP TABLE public.sentinela; --";
CREATE TABLE public.item (id int PRIMARY KEY, nome text);
CREATE TABLE "user".item (id int PRIMARY KEY, ref int REFERENCES public.item(id));
CREATE TABLE "s""; DROP TABLE public.sentinela; --"."t$1" (id int PRIMARY KEY, v varchar(10) DEFAULT $q$'; DROP TABLE sentinela; --$q$);
CREATE INDEX "ix_""; DROP TABLE sentinela; --" ON "user".item (ref);
-- dois nomes de 64+ caracteres que viram o mesmo nome truncado no MySQL (limite 64)
CREATE TABLE abcdefghij_abcdefghij_abcdefghij_abcdefghij_abcdefghij_abcdefgh (
  id int PRIMARY KEY,
  CONSTRAINT abcdefghij_abcdefghij_abcdefghij_abcdefghij_abcdefghij_chk_um CHECK (id > 0)
);
CREATE TABLE r (id int PRIMARY KEY, faixa int4range[], d numeric(1000,0) DEFAULT 1e999, iv interval[] );
CREATE INDEX ix_rcoll ON public.item (nome COLLATE "C" text_pattern_ops);
