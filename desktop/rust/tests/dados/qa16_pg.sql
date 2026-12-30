-- QA r16: tipos de data/hora, rede, money, uuid, jsonb, CHECKs complexos, reservadas
CREATE TABLE "order" (
  "key" integer GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  "user" text NOT NULL DEFAULT current_user,
  "group" varchar(20) NOT NULL DEFAULT 'geral',
  "desc" text,
  "interval" interval DAY TO SECOND(2) DEFAULT '1 day 02:03:04.5',
  criado timestamp(3) NOT NULL DEFAULT now(),
  expira timestamptz(6) DEFAULT (now() + interval '7 days'),
  hora time(2) with time zone DEFAULT '12:30:00.25+03',
  hora_sem time(0) DEFAULT CURRENT_TIME(0),
  dia date DEFAULT (CURRENT_DATE - 1),
  dur interval YEAR TO MONTH,
  preco money DEFAULT 12.34,
  CONSTRAINT ck_grupo CHECK ("group" IN ('geral','vip','bloq'))
);
COMMENT ON TABLE "order" IS 'linha 1
linha 2 com ''aspas'' e */ fim
linha 3';
COMMENT ON COLUMN "order"."desc" IS E'multi\nlinha\\barra';

CREATE TABLE rede (
  id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  ip inet NOT NULL DEFAULT '127.0.0.1',
  faixa cidr DEFAULT '10.0.0.0/8',
  mac macaddr,
  busca tsvector,
  doc xml,
  bin bytea DEFAULT '\xDEADBEEF'::bytea,
  dados jsonb NOT NULL DEFAULT '{}'::jsonb,
  nivel smallint DEFAULT 1,
  status text DEFAULT 'a',
  codigo text,
  CONSTRAINT ck_case CHECK (CASE WHEN nivel > 5 THEN status = 'alto' ELSE true END),
  CONSTRAINT ck_coalesce CHECK (COALESCE(nivel, 0) >= 0),
  CONSTRAINT ck_regex CHECK (codigo ~ '^[A-Z]{3}-[0-9]+$'),
  CONSTRAINT ck_cast CHECK (nivel::text IN ('1','2','3','10')),
  CONSTRAINT ck_json CHECK ((dados->>'tipo') IS NULL OR (dados->>'tipo') IN ('a','b'))
);
CREATE INDEX ix_rede_dados ON rede USING gin (dados);
CREATE INDEX ix_rede_tipo ON rede ((dados->>'tipo'));
CREATE INDEX ix_rede_busca ON rede USING gin (busca);

CREATE TABLE "user" (
  id bigserial PRIMARY KEY,
  "order" integer REFERENCES "order"("key") ON DELETE CASCADE,
  "select" boolean DEFAULT false,
  "limit" numeric(12,4) DEFAULT -0.0001 CHECK ("limit" BETWEEN -1 AND 1e6)
);
CREATE UNIQUE INDEX "ix_user_order_desc" ON "user" ("order" DESC, "limit");

-- nomes que colidem após truncar 64 bytes : nome de 63 bytes exatos
CREATE TABLE tabela_com_nome_bem_comprido_para_testar_truncamento_de_63_aaa (id int PRIMARY KEY);
CREATE TABLE "ação_com_acentos_multibyte_ççççççççççççççççççççççççç_x" (id int PRIMARY KEY);
