//! Os projetos: listar, criar, renomear, apagar e carregar inteiro.

use aylis::db::Db;

use super::erro;
use crate::modulos::fluxos::modelo::{Projeto, ProjetoCompleto};

// #region Consultas
// Todos os projetos, pelo nome
pub fn listar(db: &Db) -> Result<Vec<Projeto>, String> {
    let linhas = db
        .query(
            "select id, nome, descricao from projeto order by nome collate nocase",
            &[],
        )
        .map_err(erro)?;
    linhas
        .iter()
        .map(|l| {
            Ok(Projeto {
                id: l.get("id").map_err(erro)?,
                nome: l.get("nome").map_err(erro)?,
                descricao: l.get("descricao").map_err(erro)?,
            })
        })
        .collect()
}

// Um projeto pelo id
pub fn ler(db: &Db, id: i64) -> Result<Projeto, String> {
    listar(db)?
        .into_iter()
        .find(|p| p.id == id)
        .ok_or_else(|| format!("O projeto {id} não existe."))
}

// Um projeto pelo nome (sem diferença de caixa)
pub fn por_nome(db: &Db, nome: &str) -> Result<Option<Projeto>, String> {
    Ok(listar(db)?
        .into_iter()
        .find(|p| p.nome.to_lowercase() == nome.trim().to_lowercase()))
}

// Recusa outro projeto com o mesmo nome sem diferença de maiúsculas (`id`: o próprio)
fn nome_livre(db: &Db, nome: &str, id: i64) -> Result<(), String> {
    match por_nome(db, nome)? {
        Some(p) if p.id != id => Err(format!(
            "Já existe o projeto \"{}\" (nomes não diferem só por maiúsculas).",
            p.nome
        )),
        _ => Ok(()),
    }
}

// O projeto com tabelas, fluxos e ações
pub fn carregar(db: &Db, id: i64) -> Result<ProjetoCompleto, String> {
    Ok(ProjetoCompleto {
        projeto: ler(db, id)?,
        tabelas: super::tabelas::listar(db, id)?,
        fluxos: super::fluxos::listar_fluxos(db, id)?,
        acoes: super::fluxos::listar_acoes(db, id)?,
        areas: super::areas::listar(db, id)?,
    })
}
// #endregion

// #region Gravação
// Cria um projeto e devolve o id
pub fn criar(db: &Db, nome: &str, descricao: &str) -> Result<i64, String> {
    let nome = nome.trim();
    if nome.is_empty() {
        return Err("Dê um nome ao projeto.".into());
    }
    nome_livre(db, nome, 0)?;
    db.value(
        "insert into projeto (nome, descricao) values (:nome, :descricao) returning id",
        &[("nome", &nome), ("descricao", &descricao.trim())],
    )
    .map_err(erro)
}

// Troca nome e descrição
pub fn renomear(db: &Db, id: i64, nome: &str, descricao: &str) -> Result<(), String> {
    let nome = nome.trim();
    if nome.is_empty() {
        return Err("Dê um nome ao projeto.".into());
    }
    nome_livre(db, nome, id)?;
    let n = db
        .execute(
            "update projeto set nome = :nome, descricao = :descricao where id = :id",
            &[
                ("nome", &nome),
                ("descricao", &descricao.trim()),
                ("id", &id),
            ],
        )
        .map_err(erro)?;
    if n == 0 {
        return Err(format!("O projeto {id} não existe."));
    }
    Ok(())
}

// Apaga o projeto e tudo dele
pub fn apagar(db: &Db, id: i64) -> Result<(), String> {
    db.execute("delete from projeto where id = :id", &[("id", &id)])
        .map_err(erro)?;
    Ok(())
}
// #endregion
