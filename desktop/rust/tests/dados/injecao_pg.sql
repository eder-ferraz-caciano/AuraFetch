-- r11: nomes e textos com aspas, barra, ; e comentários (injeção). Nenhuma tabela legítima pode sumir
create table pl (id int primary key, v text);
comment on column pl.v is '''; drop table sentinela; --';
create table "t0'; drop table sentinela; --" ("c'; drop table sentinela; --" text default '''; drop table sentinela; --', n int check ('''; drop table sentinela; --' is not null or n > 0));
comment on table "t0'; drop table sentinela; --" is '''; drop table sentinela; --';
create table "t1$$; drop table sentinela; $$" ("c$$; drop table sentinela; $$" text default '$$; drop table sentinela; $$', n int check ('$$; drop table sentinela; $$' is not null or n > 0));
comment on table "t1$$; drop table sentinela; $$" is '$$; drop table sentinela; $$';
create table "t2$t$ ; drop table sentinela; $t$" ("c$t$ ; drop table sentinela; $t$" text default '$t$ ; drop table sentinela; $t$', n int check ('$t$ ; drop table sentinela; $t$' is not null or n > 0));
comment on table "t2$t$ ; drop table sentinela; $t$" is '$t$ ; drop table sentinela; $t$';
create table "t3*/ drop table sentinela; /*" ("c*/ drop table sentinela; /*" text default '*/ drop table sentinela; /*', n int check ('*/ drop table sentinela; /*' is not null or n > 0));
comment on table "t3*/ drop table sentinela; /*" is '*/ drop table sentinela; /*';
create table "t4\'; drop table sentinela; --" ("c\'; drop table sentinela; --" text default '\''; drop table sentinela; --', n int check ('\''; drop table sentinela; --' is not null or n > 0));
comment on table "t4\'; drop table sentinela; --" is '\''; drop table sentinela; --';
create table "t5-- 
; drop table sentinela;" ("c-- 
; drop table sentinela;" text default '-- 
; drop table sentinela;', n int check ('-- 
; drop table sentinela;' is not null or n > 0));
comment on table "t5-- 
; drop table sentinela;" is '-- 
; drop table sentinela;';
create table "t6E'\''; drop table sentinela;--" ("cE'\''; drop table sentinela;--" text default 'E''\''''; drop table sentinela;--', n int check ('E''\''''; drop table sentinela;--' is not null or n > 0));
comment on table "t6E'\''; drop table sentinela;--" is 'E''\''''; drop table sentinela;--';
create table "t7U&'\0027'; drop table sentinela;" ("cU&'\0027'; drop table sentinela;" text default 'U&''\0027''; drop table sentinela;', n int check ('U&''\0027''; drop table sentinela;' is not null or n > 0));
comment on table "t7U&'\0027'; drop table sentinela;" is 'U&''\0027''; drop table sentinela;';
create table "t8`; drop table sentinela; `" ("c`; drop table sentinela; `" text default '`; drop table sentinela; `', n int check ('`; drop table sentinela; `' is not null or n > 0));
comment on table "t8`; drop table sentinela; `" is '`; drop table sentinela; `';
create table "t9""; drop table sentinela; --" ("c""; drop table sentinela; --" text default '"; drop table sentinela; --', n int check ('"; drop table sentinela; --' is not null or n > 0));
comment on table "t9""; drop table sentinela; --" is '"; drop table sentinela; --';
create table "t10\\'; drop table sentinela;#" ("c\\'; drop table sentinela;#" text default '\\''; drop table sentinela;#', n int check ('\\''; drop table sentinela;#' is not null or n > 0));
comment on table "t10\\'; drop table sentinela;#" is '\\''; drop table sentinela;#';
create table "t11/* /* */ drop table sentinela; */" ("c/* /* */ drop table sentinela; */" text default '/* /* */ drop table sentinela; */', n int check ('/* /* */ drop table sentinela; */' is not null or n > 0));
comment on table "t11/* /* */ drop table sentinela; */" is '/* /* */ drop table sentinela; */';
create table "t12ação 🚀 '); drop table sentinela;--" ("cação 🚀 '); drop table sentinela;--" text default 'ação 🚀 ''); drop table sentinela;--', n int check ('ação 🚀 ''); drop table sentinela;--' is not null or n > 0));
comment on table "t12ação 🚀 '); drop table sentinela;--" is 'ação 🚀 ''); drop table sentinela;--';
create table "t13\'); DROP TABLE sentinela;--" ("c\'); DROP TABLE sentinela;--" text default '\''); DROP TABLE sentinela;--', n int check ('\''); DROP TABLE sentinela;--' is not null or n > 0));
comment on table "t13\'); DROP TABLE sentinela;--" is '\''); DROP TABLE sentinela;--';
create table "t14a
b
c;	DROP TABLE sentinela" ("ca
b
c;	DROP TABLE sentinela" text default 'a
b
c;	DROP TABLE sentinela', n int check ('a
b
c;	DROP TABLE sentinela' is not null or n > 0));
comment on table "t14a
b
c;	DROP TABLE sentinela" is 'a
b
c;	DROP TABLE sentinela';
create table "t15%s%n%x'; drop table sentinela" ("c%s%n%x'; drop table sentinela" text default '%s%n%x''; drop table sentinela', n int check ('%s%n%x''; drop table sentinela' is not null or n > 0));
comment on table "t15%s%n%x'; drop table sentinela" is '%s%n%x''; drop table sentinela';
create table "t16' || (select pg_sleep(5)) || '" ("c' || (select pg_sleep(5)) || '" text default ''' || (select pg_sleep(5)) || ''', n int check (''' || (select pg_sleep(5)) || ''' is not null or n > 0));
comment on table "t16' || (select pg_sleep(5)) || '" is ''' || (select pg_sleep(5)) || ''';
create table "t17''); drop table sentinela; select ('" ("c''); drop table sentinela; select ('" text default '''''); drop table sentinela; select (''', n int check ('''''); drop table sentinela; select (''' is not null or n > 0));
comment on table "t17''); drop table sentinela; select ('" is '''''); drop table sentinela; select (''';
create table "t18\\\'; drop table sentinela" ("c\\\'; drop table sentinela" text default '\\\''; drop table sentinela', n int check ('\\\''; drop table sentinela' is not null or n > 0));
comment on table "t18\\\'; drop table sentinela" is '\\\''; drop table sentinela';
create table "t19N'x'; drop table sentinela;--" ("cN'x'; drop table sentinela;--" text default 'N''x''; drop table sentinela;--', n int check ('N''x''; drop table sentinela;--' is not null or n > 0));
comment on table "t19N'x'; drop table sentinela;--" is 'N''x''; drop table sentinela;--';
create index "ix0'; drop table sentinela; --" on pl ((v || '''; drop table sentinela; --'));
create index "ix1$$; drop table sentinela; $$" on pl ((v || '$$; drop table sentinela; $$'));
create index "ix2$t$ ; drop table sentinela; $t" on pl ((v || '$t$ ; drop table sentinela; $t$'));
create index "ix3*/ drop table sentinela; /*" on pl ((v || '*/ drop table sentinela; /*'));
create index "ix4\'; drop table sentinela; --" on pl ((v || '\''; drop table sentinela; --'));
create index "ix5-- 
; drop table sentinela;" on pl ((v || '-- 
; drop table sentinela;'));
create index "ix6E'\''; drop table sentinela;--" on pl ((v || 'E''\''''; drop table sentinela;--'));
create index "ix7U&'\0027'; drop table sentinel" on pl ((v || 'U&''\0027''; drop table sentinela;'));
create index "ix8`; drop table sentinela; `" on pl ((v || '`; drop table sentinela; `'));
create index "ix9""; drop table sentinela; --" on pl ((v || '"; drop table sentinela; --'));
create table sentinela (v int);
