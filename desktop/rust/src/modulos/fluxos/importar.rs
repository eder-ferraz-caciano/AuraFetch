//! Traz tabelas reais de um banco (pelo `catalogo::ler` do diagrama de banco, só leitura) para
//! um projeto do Fluxos: tabela nova entra; a que já existe tem os campos trocados pelos do
//! banco (descrições escritas no Fluxos ficam quando o banco não tem comentário).

use aylis::db::Db;

use crate::modulos::banco::catalogo;
use crate::modulos::banco::conexao::{Conexao, TipoBanco};
use crate::modulos::banco::modelo::Diagrama;
use crate::modulos::fluxos::dados::{projetos, tabelas};
use crate::modulos::fluxos::modelo::{Campo, Indice, Tabela};

/// O que a importação fez.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Resumo {
    pub novas: usize,
    pub atualizadas: usize,
}

// #region Converter
// As tabelas do diagrama lido do banco no formato do Fluxos (views ficam de fora)
pub fn converter(d: &Diagrama) -> Vec<Tabela> {
    let ligacoes = d.todas_ligacoes();
    d.tabelas
        .iter()
        .filter(|t| !t.view)
        .map(|t| {
            let id = t.id();
            let campos = t
                .colunas
                .iter()
                .map(|c| {
                    // A FK de um campo só (as compostas viram FK do primeiro campo)
                    let fk = ligacoes.iter().find(|l| {
                        !l.inferida && l.de == id && l.de_colunas.first() == Some(&c.nome)
                    });
                    let (fk_tabela, fk_campo) = fk
                        .and_then(|l| {
                            d.tabela(&l.para).map(|r| {
                                (
                                    r.nome.clone(),
                                    l.para_colunas.first().cloned().unwrap_or_default(),
                                )
                            })
                        })
                        .unwrap_or_default();
                    Campo {
                        id: 0,
                        nome: c.nome.clone(),
                        tipo: c.tipo.clone(),
                        pk: c.pk,
                        nulo: c.nulo,
                        padrao: c.padrao.clone(),
                        descricao: c.comentario.clone(),
                        fk_tabela,
                        fk_campo,
                    }
                })
                .collect();
            let indices = t
                .indices
                .iter()
                .map(|i| Indice {
                    nome: i.nome.clone(),
                    unico: i.unico,
                    campos: i.colunas.clone(),
                })
                .collect();
            Tabela {
                id: 0,
                schema: t.schema.clone(),
                nome: t.nome.clone(),
                descricao: t.comentario.clone(),
                campos,
                indices,
                area: String::new(),
            }
        })
        .collect()
}
// #endregion

// #region Gravar
// Grava as tabelas no projeto (numa transação)
pub fn gravar(db: &Db, projeto: i64, novas: &[Tabela]) -> Result<Resumo, String> {
    let atual = projetos::carregar(db, projeto)?;
    db.transaction(|db| -> Result<Resumo, String> {
        let mut r = Resumo::default();
        for t in novas {
            match atual.tabela(&t.nome) {
                None => {
                    tabelas::criar(db, projeto, t)?;
                    r.novas += 1;
                }
                Some(antes) => {
                    let mut t = t.clone();
                    if t.descricao.is_empty() {
                        t.descricao = antes.descricao.clone();
                    }
                    for c in &mut t.campos {
                        if c.descricao.is_empty() {
                            c.descricao = antes
                                .campo(&c.nome)
                                .map(|x| x.descricao.clone())
                                .unwrap_or_default();
                        }
                    }
                    tabelas::salvar(db, projeto, antes.id, &t)?;
                    r.atualizadas += 1;
                }
            }
        }
        Ok(r)
    })
}

// Conecta (só leitura), lê o catálogo e devolve as tabelas convertidas
pub fn ler_do_banco(conexao: &Conexao, senha: &str) -> Result<Vec<Tabela>, String> {
    if !matches!(conexao.tipo, TipoBanco::Postgres | TipoBanco::Mysql) {
        return Err("A importação do Fluxos lê PostgreSQL ou MySQL.".into());
    }
    let externo = conexao.conectar(senha)?;
    let d = catalogo::ler(&externo, conexao.tipo, &conexao.banco)?;
    Ok(converter(&d))
}
// #endregion

#[cfg(test)]
mod testes {
    use super::*;
    use crate::modulos::banco::modelo::{Coluna, Ligacao, Tabela as TabelaBanco};

    #[test]
    fn converte_fk_e_ignora_view() {
        let mut d = Diagrama::default();
        d.tabelas.push(TabelaBanco {
            schema: "public".into(),
            nome: "raca".into(),
            colunas: vec![Coluna {
                nome: "id".into(),
                tipo: "integer".into(),
                pk: true,
                ..Default::default()
            }],
            ..Default::default()
        });
        d.tabelas.push(TabelaBanco {
            schema: "public".into(),
            nome: "animal".into(),
            colunas: vec![
                Coluna {
                    nome: "id".into(),
                    tipo: "integer".into(),
                    pk: true,
                    ..Default::default()
                },
                Coluna {
                    nome: "raca_id".into(),
                    tipo: "integer".into(),
                    nulo: true,
                    ..Default::default()
                },
            ],
            ..Default::default()
        });
        d.tabelas.push(TabelaBanco {
            schema: "public".into(),
            nome: "v_animal".into(),
            view: true,
            ..Default::default()
        });
        d.ligacoes.push(Ligacao {
            nome: "fk".into(),
            de: "public.animal".into(),
            de_colunas: vec!["raca_id".into()],
            para: "public.raca".into(),
            para_colunas: vec!["id".into()],
            ..Default::default()
        });
        let t = converter(&d);
        assert_eq!(t.len(), 2);
        let animal = t.iter().find(|t| t.nome == "animal").unwrap();
        assert_eq!(animal.campo("raca_id").unwrap().fk_tabela, "raca");
        assert_eq!(animal.campo("raca_id").unwrap().fk_campo, "id");
    }
}
