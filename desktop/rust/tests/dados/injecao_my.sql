-- r11: nomes e textos com aspas, barra, ; e crase (injeção); o NUL no CHECK sai escapado
create table `t0'; drop table sentinela; --` (`c'; drop table sentinela; --` varchar(80) default '''; drop table sentinela; --', n int, check (n > 0 or '''; drop table sentinela; --' is not null)) comment '''; drop table sentinela; --';
create table `t4\\'; drop table sentinela; --` (`c\\'; drop` varchar(80) default '\\''; drop table sentinela; --' comment '\\''; drop', n int, constraint ck_t4 check (n > 0 or '\\''; drop' is not null));
create table `t8``; drop table sentinela; ``` (`c``; x` varchar(40) default '`; drop table sentinela; `', n int);
create table `t9"; drop table sentinela; --` (`c"; x` varchar(40) default '"; drop table sentinela; --', n int);
create table t_nul (a varchar(10), constraint ck_nul check (a <> '\0'));
create table `t12ação '); drop table sentinela;#` (id int primary key, v varchar(40) default 'ação 🚀 ''); drop table sentinela;#');
create table sentinela (v int);
