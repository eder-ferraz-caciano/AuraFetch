-- QA r16: injeção via expressões recusadas que viram comentário
CREATE TABLE inj_alvo (id int PRIMARY KEY);
CREATE TABLE inj (
  id int PRIMARY KEY,
  quem text DEFAULT (current_user || '*/ DEFAULT ''x'', pwn_col int, /*'),
  dados jsonb,
  cod text,
  CONSTRAINT ck_nl CHECK (cod ~ '^a
DROP TABLE inj_alvo; -- ' OR cod IS NULL),
  CONSTRAINT ck_nl2 CHECK ((dados->>'k
*/ DROP TABLE inj_alvo; /*') IS NULL)
);
CREATE INDEX ix_nl ON inj ((dados->>'z
DROP TABLE inj_alvo;
'));
