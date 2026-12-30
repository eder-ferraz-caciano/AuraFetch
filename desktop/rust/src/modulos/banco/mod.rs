//! Diagrama de banco de dados: o modelo (tabelas, campos e ligações), a leitura do catálogo
//! (só leitura), a inferência de FKs, o layout, o DDL e as exportações.

pub mod catalogo;
pub mod cena;
pub mod conexao;
pub mod ddl;
pub mod diagrama_er;
pub mod edicao;
pub mod importar;
pub mod inferencia;
pub mod layout;
pub mod modelo;
pub mod planilha;
pub mod rele;
pub mod reservadas;
pub mod seguro;
pub mod traducao;
pub mod visao;
