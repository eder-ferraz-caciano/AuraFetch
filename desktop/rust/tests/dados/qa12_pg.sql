-- Fixture da QA r12 (src.sql), com os papéis descartáveis aurafetch_mz_*
DO $$ BEGIN CREATE ROLE aurafetch_mz_g1 NOLOGIN; EXCEPTION WHEN duplicate_object THEN NULL; END $$;
DO $$ BEGIN CREATE ROLE aurafetch_mz_g2 NOLOGIN; EXCEPTION WHEN duplicate_object THEN NULL; END $$;
DO $$ BEGIN CREATE ROLE aurafetch_mz_tmp NOLOGIN; EXCEPTION WHEN duplicate_object THEN NULL; END $$;
DO $$ BEGIN CREATE ROLE "aurafetch_mz_x""; drop table public.sentinela; --" NOLOGIN; EXCEPTION WHEN duplicate_object THEN NULL; END $$;
create schema ext; create schema app; create schema "Esq;x";
create extension pg_trgm schema ext;
create extension citext schema app;
create extension btree_gist;
create extension hstore schema "Esq;x";
create table public.sentinela(id int); insert into public.sentinela select generate_series(1,42);
create table app.cliente(
  id int generated always as identity (start with 7 increment by 5) primary key,
  nome app.citext not null,
  email text compression lz4,
  bio text storage external,
  apelido varchar(40) storage main,
  dono name default current_user);
comment on table app.cliente is 'Cliente com ''aspas'', "duplas", barra \ e emoji 🐄';
comment on column app.cliente.nome is E'linha1\nlinha2 \\ fim 😀 ''x''';
comment on column app.cliente.email is 'termina em barra \';
alter table app.cliente enable row level security;
alter table app.cliente force row level security;
create policy p_sel on app.cliente as permissive for select to aurafetch_mz_g1, aurafetch_mz_g2 using (dono = current_user);
create policy p_ins on app.cliente as restrictive for insert to aurafetch_mz_g1 with check (length(nome::text) < 100);
create policy p_upd on app.cliente for update using (true) with check (dono = current_user and apelido <> 'x'' ); drop table public.sentinela; --');
create policy "p ' ; drop table public.sentinela; --" on app.cliente for delete to public using (id > 0);
create policy p_inj on app.cliente for all to "aurafetch_mz_x""; drop table public.sentinela; --" using (nome::text <> $$'); drop table public.sentinela; --$$);
create table app.so_rls(x int); alter table app.so_rls enable row level security;
grant usage on schema app to aurafetch_mz_g1;
grant select (id, nome), update (nome), insert (nome, email) on app.cliente to aurafetch_mz_g1;
grant select, references on app.cliente to aurafetch_mz_g2 with grant option;
grant select on app.so_rls to "aurafetch_mz_x""; drop table public.sentinela; --";
grant select, insert on app.so_rls to aurafetch_mz_tmp;
alter default privileges in schema app grant select on tables to aurafetch_mz_g2;
alter default privileges for role current_user in schema app grant execute on functions to aurafetch_mz_g1;
-- herança múltipla
create table app.base_a(a int not null, criado timestamptz default now());
create table app.base_b(b text check (b <> ''));
create table app.filho_ab(c int, primary key (a)) inherits (app.base_a, app.base_b);
comment on table app.filho_ab is 'herda de a e b';
-- herança junto com partição
create table app.medicao(id int, dt date not null, v numeric(10,2)) partition by range (dt);
create table app.medicao_2026 partition of app.medicao for values from ('2026-01-01') to ('2027-01-01');
create table app.medicao_def partition of app.medicao default;
create table app.medicao_hist(arquivada bool default true) inherits (app.base_a);
create table app.part_herda(x int) partition by list (x);
create table app.part_herda_1 partition of app.part_herda for values in (1);
-- nomes estranhos
create table app."nm\ ' "" ; 
fim " (id int primary key, "col\ ' ; 
 " text default 'v\ '' ; 🐄', "esp " int check ("esp " > 0));
comment on table app."nm\ ' "" ; 
fim " is 'tabela \ estranha '' ; -- 🐄';
create index "ix\ ' ; 
" on app."nm\ ' "" ; 
fim " ("esp ");
create table "Esq;x"."T;\" (k int references app."nm\ ' "" ; 
fim "(id));
-- funções e triggers
create function app.f_sql(x int) returns int language sql immutable as $$ select x*2 $$;
create function app.f_trg() returns trigger language plpgsql as $f$ begin new.dono := current_user; return new; end $f$;
create trigger tg_cli before insert on app.cliente for each row execute function app.f_trg();
create function app."f'q;"(t text) returns text language sql as 'select t || ''\''' ;
create function app.f_tr2() returns trigger language plpgsql as $$ begin raise notice 'x'; return null; end $$;
create trigger "tg ' ;" after delete on app.filho_ab for each statement execute function app.f_tr2();
create index ix_trgm on app.cliente using gin ((nome::text) ext.gin_trgm_ops);
create table app.reserva(sala int, periodo tsrange, exclude using gist (sala with =, periodo with &&));
create materialized view app.mv as select id from app.cliente;
create function app.f_evt() returns event_trigger language plpgsql as $$ begin end $$;
create event trigger qa12_evt on ddl_command_start execute function app.f_evt();
create publication qa12_pub for table app.so_rls;
comment on index app.ix_trgm is 'índice ''trgm'' \ 🐄';
comment on constraint cliente_pkey on app.cliente is 'pk \ ''';
comment on extension citext is 'ext comentada';
grant all on app.reserva to aurafetch_mz_g1 with grant option;
grant execute on function app.f_sql(int) to aurafetch_mz_g2;
