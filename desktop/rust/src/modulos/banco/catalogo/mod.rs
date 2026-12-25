//! Leitura do schema pelo catálogo do banco (information_schema ou o catálogo próprio): só
//! SELECT, nada é alterado. Cada banco dá quatro consultas com as mesmas colunas, e o
//! [`montar`] junta tudo no [`Diagrama`].

mod mysql;
mod postgres;
mod sqlite;
mod sqlserver;

use std::collections::BTreeMap;

use aylis::db::{Db, DbRow};
use aylis::core::providers::DbValue;

use crate::modulos::banco::conexao::TipoBanco;
use crate::modulos::banco::modelo::{Coluna, Diagrama, Ligacao, Tabela};

// #region Tipos
/// As consultas de um banco, todas com as colunas em minúsculas:
/// - `tabelas`: esquema, nome, tipo (`BASE TABLE`/`VIEW`), comentario
/// - `colunas`: esquema, tabela, nome, tipo, nulo (`YES`/`NO`), padrao, comentario, ordem
/// - `chaves`: esquema, tabela, coluna, tipo (`PRIMARY KEY`/`UNIQUE`), restricao
/// - `fks`: nome, esquema, tabela, coluna, ref_esquema, ref_tabela, ref_coluna, posicao
pub struct Consultas {
    pub tabelas: &'static str,
    pub colunas: &'static str,
    pub chaves: &'static str,
    pub fks: &'static str,
}

/// As linhas já lidas, em texto (o [`montar`] não depende do banco).
#[derive(Default)]
pub struct Linhas {
    pub tabelas: Vec<BTreeMap<String, String>>,
    pub colunas: Vec<BTreeMap<String, String>>,
    pub chaves: Vec<BTreeMap<String, String>>,
    pub fks: Vec<BTreeMap<String, String>>,
}
// #endregion

// #region Leitura
// As consultas do banco
pub fn consultas(tipo: TipoBanco) -> &'static Consultas {
    match tipo {
        TipoBanco::Postgres => &postgres::CONSULTAS,
        TipoBanco::Mysql => &mysql::CONSULTAS,
        TipoBanco::Sqlserver => &sqlserver::CONSULTAS,
        TipoBanco::Sqlite => &sqlite::CONSULTAS,
    }
}

// Lê o schema inteiro do banco conectado (só leitura)
pub fn ler(db: &Db, tipo: TipoBanco, nome: &str) -> Result<Diagrama, String> {
    let c = consultas(tipo);
    let linhas = Linhas {
        tabelas: consultar(db, c.tabelas, "tabelas")?,
        colunas: consultar(db, c.colunas, "campos")?,
        chaves: consultar(db, c.chaves, "chaves")?,
        fks: consultar(db, c.fks, "chaves estrangeiras")?,
    };
    let mut diagrama = montar(&linhas);
    diagrama.nome = nome.to_string();
    diagrama.origem = tipo.chave().into();
    Ok(diagrama)
}

// Roda uma consulta e devolve as linhas em texto
fn consultar(db: &Db, sql: &str, oque: &str) -> Result<Vec<BTreeMap<String, String>>, String> {
    let linhas = db.query(sql, &[]).map_err(|e| format!("não foi possível ler as {oque} do catálogo: {}. A leitura foi interrompida; leia de novo.", crate::modulos::banco::conexao::limpar_erro(&e.to_string())))?;
    Ok(linhas.iter().map(linha_em_texto).collect())
}

// Uma linha do banco em texto (nomes das colunas em minúsculas)
fn linha_em_texto(linha: &DbRow) -> BTreeMap<String, String> {
    linha
        .columns()
        .iter()
        .zip(linha.values())
        .map(|(nome, valor)| (nome.to_lowercase(), valor_em_texto(valor)))
        .collect()
}

// Um valor do banco em texto (bytes em UTF-8, como o MySQL devolve o information_schema)
fn valor_em_texto(valor: &DbValue) -> String {
    match valor {
        DbValue::Null => String::new(),
        DbValue::Bytes(b) => String::from_utf8_lossy(b).into_owned(),
        outro => <String as aylis::db::FromDb>::from_db(outro).unwrap_or_default(),
    }
}
// #endregion

// #region Montagem
// Junta as linhas do catálogo no diagrama (tabelas, campos, PK, únicos e FKs)
pub fn montar(linhas: &Linhas) -> Diagrama {
    let campo = |l: &BTreeMap<String, String>, k: &str| l.get(k).cloned().unwrap_or_default();
    let id = |esquema: &str, nome: &str| if esquema.is_empty() { nome.to_string() } else { format!("{esquema}.{nome}") };

    let mut tabelas: Vec<Tabela> = linhas
        .tabelas
        .iter()
        .map(|l| Tabela {
            schema: campo(l, "esquema"),
            nome: campo(l, "nome"),
            comentario: campo(l, "comentario"),
            view: campo(l, "tipo").to_uppercase().contains("VIEW"),
            ..Default::default()
        })
        .collect();
    tabelas.sort_by(|a, b| (a.schema.as_str(), a.nome.as_str()).cmp(&(b.schema.as_str(), b.nome.as_str())));
    let indice: BTreeMap<String, usize> = tabelas.iter().enumerate().map(|(i, t)| (t.id(), i)).collect();

    // Campos na ordem do banco
    let mut colunas: Vec<&BTreeMap<String, String>> = linhas.colunas.iter().collect();
    colunas.sort_by_key(|l| campo(l, "ordem").parse::<i64>().unwrap_or(0));
    for l in colunas {
        if let Some(&i) = indice.get(&id(&campo(l, "esquema"), &campo(l, "tabela"))) {
            tabelas[i].colunas.push(Coluna {
                nome: campo(l, "nome"),
                tipo: campo(l, "tipo"),
                nulo: campo(l, "nulo").eq_ignore_ascii_case("YES"),
                padrao: campo(l, "padrao"),
                comentario: campo(l, "comentario"),
                ..Default::default()
            });
        }
    }

    // PK e únicos (único só vale num campo sozinho na restrição)
    let mut por_restricao: BTreeMap<(String, String), Vec<&BTreeMap<String, String>>> = BTreeMap::new();
    for l in &linhas.chaves {
        por_restricao
            .entry((id(&campo(l, "esquema"), &campo(l, "tabela")), campo(l, "restricao")))
            .or_default()
            .push(l);
    }
    for ((tabela, _), membros) in por_restricao {
        let Some(&i) = indice.get(&tabela) else { continue };
        for l in &membros {
            let nome = campo(l, "coluna");
            if let Some(c) = tabelas[i].colunas.iter_mut().find(|c| c.nome == nome) {
                if campo(l, "tipo").to_uppercase().starts_with("PRIMARY") {
                    c.pk = true;
                    c.nulo = false;
                } else if membros.len() == 1 {
                    c.unico = true;
                }
            }
        }
    }

    // FKs: agrupadas pelo nome (FK de vários campos), na ordem das posições
    let mut fks: BTreeMap<(String, String), Vec<&BTreeMap<String, String>>> = BTreeMap::new();
    for l in &linhas.fks {
        fks.entry((id(&campo(l, "esquema"), &campo(l, "tabela")), campo(l, "nome"))).or_default().push(l);
    }
    let mut ligacoes = Vec::new();
    for ((de, nome), mut membros) in fks {
        membros.sort_by_key(|l| campo(l, "posicao").parse::<i64>().unwrap_or(0));
        let para = id(&campo(membros[0], "ref_esquema"), &campo(membros[0], "ref_tabela"));
        let mut para_colunas: Vec<String> = membros.iter().map(|l| campo(l, "ref_coluna")).collect();
        // SQLite: FK sem o campo referenciado aponta para a PK
        if para_colunas.iter().all(|c| c.is_empty())
            && let Some(&i) = indice.get(&para) {
                para_colunas = tabelas[i].colunas.iter().filter(|c| c.pk).map(|c| c.nome.clone()).collect();
            }
        ligacoes.push(Ligacao {
            nome,
            de,
            de_colunas: membros.iter().map(|l| campo(l, "coluna")).collect(),
            para,
            para_colunas,
            inferida: false,
        });
    }
    Diagrama { versao: Diagrama::VERSAO, tabelas, ligacoes, ..Default::default() }
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    // Uma linha a partir de pares
    fn l(pares: &[(&str, &str)]) -> BTreeMap<String, String> {
        pares.iter().map(|(k, v)| ((*k).to_string(), (*v).to_string())).collect()
    }

    #[test]
    fn monta_tabelas_pk_unico_e_fk_composta() {
        let linhas = Linhas {
            tabelas: vec![
                l(&[("esquema", "public"), ("nome", "pedido"), ("tipo", "BASE TABLE")]),
                l(&[("esquema", "public"), ("nome", "item"), ("tipo", "BASE TABLE")]),
                l(&[("esquema", "public"), ("nome", "resumo"), ("tipo", "VIEW")]),
            ],
            colunas: vec![
                l(&[("esquema", "public"), ("tabela", "pedido"), ("nome", "numero"), ("tipo", "int"), ("nulo", "NO"), ("ordem", "2")]),
                l(&[("esquema", "public"), ("tabela", "pedido"), ("nome", "loja"), ("tipo", "int"), ("nulo", "NO"), ("ordem", "1")]),
                l(&[("esquema", "public"), ("tabela", "item"), ("nome", "loja"), ("tipo", "int"), ("nulo", "YES"), ("ordem", "1")]),
                l(&[("esquema", "public"), ("tabela", "item"), ("nome", "numero"), ("tipo", "int"), ("nulo", "YES"), ("ordem", "2")]),
                l(&[("esquema", "public"), ("tabela", "item"), ("nome", "sku"), ("tipo", "text"), ("nulo", "NO"), ("ordem", "3")]),
            ],
            chaves: vec![
                l(&[("esquema", "public"), ("tabela", "pedido"), ("coluna", "loja"), ("tipo", "PRIMARY KEY"), ("restricao", "pk")]),
                l(&[("esquema", "public"), ("tabela", "pedido"), ("coluna", "numero"), ("tipo", "PRIMARY KEY"), ("restricao", "pk")]),
                l(&[("esquema", "public"), ("tabela", "item"), ("coluna", "sku"), ("tipo", "UNIQUE"), ("restricao", "u1")]),
            ],
            fks: vec![
                l(&[("nome", "fk"), ("esquema", "public"), ("tabela", "item"), ("coluna", "numero"), ("ref_esquema", "public"), ("ref_tabela", "pedido"), ("ref_coluna", "numero"), ("posicao", "2")]),
                l(&[("nome", "fk"), ("esquema", "public"), ("tabela", "item"), ("coluna", "loja"), ("ref_esquema", "public"), ("ref_tabela", "pedido"), ("ref_coluna", "loja"), ("posicao", "1")]),
            ],
        };
        let d = montar(&linhas);
        let pedido = d.tabela("public.pedido").unwrap();
        assert_eq!(pedido.colunas.iter().map(|c| c.nome.as_str()).collect::<Vec<_>>(), ["loja", "numero"]);
        assert!(pedido.colunas.iter().all(|c| c.pk));
        assert!(d.tabela("public.item").unwrap().coluna("sku").unwrap().unico);
        assert!(d.tabela("public.resumo").unwrap().view);
        assert_eq!(d.ligacoes.len(), 1);
        assert_eq!(d.ligacoes[0].de_colunas, ["loja", "numero"]);
        assert_eq!(d.ligacoes[0].para, "public.pedido");
    }

    #[test]
    fn fk_sqlite_sem_campo_vai_para_a_pk() {
        let linhas = Linhas {
            tabelas: vec![l(&[("nome", "a")]), l(&[("nome", "b")])],
            colunas: vec![l(&[("tabela", "a"), ("nome", "id")]), l(&[("tabela", "b"), ("nome", "a_id")])],
            chaves: vec![l(&[("tabela", "a"), ("coluna", "id"), ("tipo", "PRIMARY KEY"), ("restricao", "pk")])],
            fks: vec![l(&[("nome", "f"), ("tabela", "b"), ("coluna", "a_id"), ("ref_tabela", "a"), ("ref_coluna", "")])],
        };
        assert_eq!(montar(&linhas).ligacoes[0].para_colunas, ["id"]);
    }
}
// #endregion
