//! Leitura do schema pelo catálogo do banco (information_schema ou o catálogo próprio): só
//! SELECT, nada é alterado. Cada banco dá quatro consultas com as mesmas colunas, e o
//! [`montar`] junta tudo no [`Diagrama`].

mod mysql;
mod postgres;
mod sqlite;
mod sqlserver;

use std::collections::BTreeMap;

use aylis::core::providers::DbValue;
use aylis::db::{Db, DbRow};

use crate::modulos::banco::conexao::TipoBanco;
use crate::modulos::banco::modelo::{
    Coluna, Diagrama, Indice, Ligacao, Regra, Tabela, TipoUsuario,
};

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
    /// Opcionais (os bancos que não têm ficam sem): `tipos` (esquema, nome, tipo enum/dominio,
    /// valores um por linha, base, regra, nao_nulo), `regras` (esquema, tabela, nome,
    /// definicao `CHECK (...)`) e `indices` (esquema, tabela, nome, unico, definicao, colunas
    /// uma por linha, expressao).
    pub tipos: Option<&'static str>,
    pub regras: Option<&'static str>,
    pub indices: Option<&'static str>,
}

/// As linhas já lidas, em texto (o [`montar`] não depende do banco).
#[derive(Default)]
pub struct Linhas {
    pub tabelas: Vec<BTreeMap<String, String>>,
    pub colunas: Vec<BTreeMap<String, String>>,
    pub chaves: Vec<BTreeMap<String, String>>,
    pub fks: Vec<BTreeMap<String, String>>,
    pub tipos: Vec<BTreeMap<String, String>>,
    pub regras: Vec<BTreeMap<String, String>>,
    pub indices: Vec<BTreeMap<String, String>>,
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
    // O AUTO_INCREMENT do information_schema.TABLES vem de um cache (até 24 h no MySQL 8):
    // nesta sessão, o valor de agora (o MariaDB não tem a variável, e tudo bem)
    if tipo == TipoBanco::Mysql {
        let _ = db.execute("SET SESSION information_schema_stats_expiry = 0", &[]);
    }
    let c = consultas(tipo);
    let linhas = Linhas {
        tabelas: consultar(db, c.tabelas, "as tabelas")?,
        colunas: consultar(db, c.colunas, "os campos")?,
        chaves: consultar(db, c.chaves, "as chaves")?,
        fks: consultar(db, c.fks, "as chaves estrangeiras")?,
        tipos: c
            .tipos
            .map(|sql| consultar(db, sql, "os tipos"))
            .transpose()?
            .unwrap_or_default(),
        regras: c
            .regras
            .map(|sql| consultar(db, sql, "as regras (CHECK)"))
            .transpose()?
            .unwrap_or_default(),
        indices: c
            .indices
            .map(|sql| consultar(db, sql, "os índices"))
            .transpose()?
            .unwrap_or_default(),
    };
    let mut diagrama = montar(&linhas);
    // O pg_get_expr quebra o CASE em linhas; no diagrama (e no editor, um campo por linha) a
    // expressão fica numa linha só
    for t in &mut diagrama.tabelas {
        for c in &mut t.colunas {
            c.padrao = uma_linha(&c.padrao);
            c.gerada = uma_linha(&c.gerada);
        }
        for r in &mut t.regras {
            r.expressao = uma_linha(&r.expressao);
        }
    }
    if tipo == TipoBanco::Mysql {
        for t in &mut diagrama.tabelas {
            for c in &mut t.colunas {
                c.padrao = mysql::normalizar(&c.padrao);
                c.gerada = mysql::normalizar(&c.gerada);
            }
            for r in &mut t.regras {
                r.expressao = mysql::normalizar(&r.expressao);
            }
        }
    }
    diagrama.nome = nome.to_string();
    diagrama.origem = tipo.chave().into();
    Ok(diagrama)
}

// Junta as quebras de linha (e o recuo depois delas) fora de aspas num espaço só
fn uma_linha(texto: &str) -> String {
    let mut saida = String::with_capacity(texto.len());
    let mut aspas: Option<char> = None;
    let mut espaco = false;
    for c in texto.chars() {
        match aspas {
            Some(a) => {
                saida.push(c);
                if c == a {
                    aspas = None;
                }
            }
            None if c == '\n' || c == '\r' || (espaco && c.is_whitespace()) => {
                if !espaco {
                    saida.push(' ');
                }
                espaco = true;
            }
            None => {
                if c == '\'' || c == '"' {
                    aspas = Some(c);
                }
                espaco = false;
                saida.push(c);
            }
        }
    }
    saida.trim().to_string()
}

// Roda uma consulta e devolve as linhas em texto
fn consultar(db: &Db, sql: &str, oque: &str) -> Result<Vec<BTreeMap<String, String>>, String> {
    let linhas = db.query(sql, &[]).map_err(|e| {
        let bruto = e.to_string();
        let motivo = crate::modulos::banco::conexao::erro_conhecido(&bruto).map(str::to_string).unwrap_or_else(|| crate::modulos::banco::conexao::limpar_erro(&bruto));
        format!("não foi possível ler {oque} do catálogo: {motivo}. A leitura foi interrompida; leia de novo.")
    })?;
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
    let id = |esquema: &str, nome: &str| {
        if esquema.is_empty() {
            nome.to_string()
        } else {
            format!("{esquema}.{nome}")
        }
    };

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
    tabelas.sort_by(|a, b| {
        (a.schema.as_str(), a.nome.as_str()).cmp(&(b.schema.as_str(), b.nome.as_str()))
    });
    let indice: BTreeMap<String, usize> = tabelas
        .iter()
        .enumerate()
        .map(|(i, t)| (t.id(), i))
        .collect();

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
                gerada: campo(l, "gerada"),
                identidade: campo(l, "identidade"),
                gerada_virtual: campo(l, "gerada_virtual") == "YES",
                seq_inicio: campo(l, "seq_inicio").parse().ok(),
                seq_passo: campo(l, "seq_passo").parse().ok(),
                seq_atual: campo(l, "seq_atual").parse().ok(),
                ao_atualizar: campo(l, "ao_atualizar"),
                ..Default::default()
            });
        }
    }

    // PK e únicos (único só vale num campo sozinho na restrição)
    let mut por_restricao: BTreeMap<(String, String), Vec<&BTreeMap<String, String>>> =
        BTreeMap::new();
    for l in &linhas.chaves {
        por_restricao
            .entry((
                id(&campo(l, "esquema"), &campo(l, "tabela")),
                campo(l, "restricao"),
            ))
            .or_default()
            .push(l);
    }
    for ((tabela, _), membros) in por_restricao {
        let Some(&i) = indice.get(&tabela) else {
            continue;
        };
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
        fks.entry((
            id(&campo(l, "esquema"), &campo(l, "tabela")),
            campo(l, "nome"),
        ))
        .or_default()
        .push(l);
    }
    let mut ligacoes = Vec::new();
    for ((de, nome), mut membros) in fks {
        membros.sort_by_key(|l| campo(l, "posicao").parse::<i64>().unwrap_or(0));
        let para = id(
            &campo(membros[0], "ref_esquema"),
            &campo(membros[0], "ref_tabela"),
        );
        let mut para_colunas: Vec<String> =
            membros.iter().map(|l| campo(l, "ref_coluna")).collect();
        // SQLite: FK sem o campo referenciado aponta para a PK
        if para_colunas.iter().all(|c| c.is_empty())
            && let Some(&i) = indice.get(&para)
        {
            para_colunas = tabelas[i]
                .colunas
                .iter()
                .filter(|c| c.pk)
                .map(|c| c.nome.clone())
                .collect();
        }
        ligacoes.push(Ligacao {
            nome,
            de,
            de_colunas: membros.iter().map(|l| campo(l, "coluna")).collect(),
            para,
            para_colunas,
            inferida: false,
            ao_excluir: acao(&campo(membros[0], "ao_excluir")),
            ao_atualizar: acao(&campo(membros[0], "ao_atualizar")),
        });
    }

    // CHECK e índices de cada tabela
    for l in &linhas.regras {
        if let Some(&i) = indice.get(&id(&campo(l, "esquema"), &campo(l, "tabela"))) {
            let definicao = campo(l, "definicao");
            tabelas[i].regras.push(Regra {
                nome: campo(l, "nome"),
                expressao: expressao_do_check(&definicao),
            });
        }
    }
    for l in &linhas.indices {
        if let Some(&i) = indice.get(&id(&campo(l, "esquema"), &campo(l, "tabela"))) {
            let expressao = campo(l, "expressao").eq_ignore_ascii_case("YES");
            tabelas[i].indices.push(Indice {
                nome: campo(l, "nome"),
                colunas: if expressao {
                    Vec::new()
                } else {
                    campo(l, "colunas").lines().map(str::to_string).collect()
                },
                unico: campo(l, "unico").eq_ignore_ascii_case("YES"),
                definicao: campo(l, "definicao"),
            });
        }
    }
    for t in &mut tabelas {
        t.regras.sort_by(|a, b| a.nome.cmp(&b.nome));
        t.indices.sort_by(|a, b| a.nome.cmp(&b.nome));
    }

    // Tipos do usuário (enum e domínio)
    let mut tipos: Vec<TipoUsuario> = linhas
        .tipos
        .iter()
        .map(|l| TipoUsuario {
            schema: campo(l, "esquema"),
            nome: campo(l, "nome"),
            tipo: campo(l, "tipo"),
            valores: campo(l, "valores").lines().map(str::to_string).collect(),
            base: campo(l, "base"),
            regra: campo(l, "regra"),
            nao_nulo: campo(l, "nao_nulo").eq_ignore_ascii_case("YES"),
        })
        .collect();
    tipos.sort_by(|a, b| {
        (a.schema.as_str(), a.nome.as_str()).cmp(&(b.schema.as_str(), b.nome.as_str()))
    });
    Diagrama {
        versao: Diagrama::VERSAO,
        tabelas,
        ligacoes,
        tipos,
        ..Default::default()
    }
}

// A ação da FK no formato do DDL ("" para NO ACTION)
fn acao(texto: &str) -> String {
    let t = texto.trim().to_uppercase();
    if t == "NO ACTION" { String::new() } else { t }
}

// `CHECK ((valor >= 0))` → `(valor >= 0)` (o que vai dentro do CHECK do DDL)
fn expressao_do_check(definicao: &str) -> String {
    let d = definicao.trim();
    let d = d.strip_prefix("CHECK").map(str::trim).unwrap_or(d);
    let d = d.strip_suffix("NOT VALID").map(str::trim).unwrap_or(d);
    d.strip_prefix('(')
        .and_then(|r| r.strip_suffix(')'))
        .map(str::trim)
        .unwrap_or(d)
        .to_string()
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    // Uma linha a partir de pares
    fn l(pares: &[(&str, &str)]) -> BTreeMap<String, String> {
        pares
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect()
    }

    #[test]
    fn monta_tabelas_pk_unico_e_fk_composta() {
        let linhas = Linhas {
            tabelas: vec![
                l(&[
                    ("esquema", "public"),
                    ("nome", "pedido"),
                    ("tipo", "BASE TABLE"),
                ]),
                l(&[
                    ("esquema", "public"),
                    ("nome", "item"),
                    ("tipo", "BASE TABLE"),
                ]),
                l(&[("esquema", "public"), ("nome", "resumo"), ("tipo", "VIEW")]),
            ],
            colunas: vec![
                l(&[
                    ("esquema", "public"),
                    ("tabela", "pedido"),
                    ("nome", "numero"),
                    ("tipo", "int"),
                    ("nulo", "NO"),
                    ("ordem", "2"),
                ]),
                l(&[
                    ("esquema", "public"),
                    ("tabela", "pedido"),
                    ("nome", "loja"),
                    ("tipo", "int"),
                    ("nulo", "NO"),
                    ("ordem", "1"),
                ]),
                l(&[
                    ("esquema", "public"),
                    ("tabela", "item"),
                    ("nome", "loja"),
                    ("tipo", "int"),
                    ("nulo", "YES"),
                    ("ordem", "1"),
                ]),
                l(&[
                    ("esquema", "public"),
                    ("tabela", "item"),
                    ("nome", "numero"),
                    ("tipo", "int"),
                    ("nulo", "YES"),
                    ("ordem", "2"),
                ]),
                l(&[
                    ("esquema", "public"),
                    ("tabela", "item"),
                    ("nome", "sku"),
                    ("tipo", "text"),
                    ("nulo", "NO"),
                    ("ordem", "3"),
                ]),
            ],
            chaves: vec![
                l(&[
                    ("esquema", "public"),
                    ("tabela", "pedido"),
                    ("coluna", "loja"),
                    ("tipo", "PRIMARY KEY"),
                    ("restricao", "pk"),
                ]),
                l(&[
                    ("esquema", "public"),
                    ("tabela", "pedido"),
                    ("coluna", "numero"),
                    ("tipo", "PRIMARY KEY"),
                    ("restricao", "pk"),
                ]),
                l(&[
                    ("esquema", "public"),
                    ("tabela", "item"),
                    ("coluna", "sku"),
                    ("tipo", "UNIQUE"),
                    ("restricao", "u1"),
                ]),
            ],
            fks: vec![
                l(&[
                    ("nome", "fk"),
                    ("esquema", "public"),
                    ("tabela", "item"),
                    ("coluna", "numero"),
                    ("ref_esquema", "public"),
                    ("ref_tabela", "pedido"),
                    ("ref_coluna", "numero"),
                    ("posicao", "2"),
                ]),
                l(&[
                    ("nome", "fk"),
                    ("esquema", "public"),
                    ("tabela", "item"),
                    ("coluna", "loja"),
                    ("ref_esquema", "public"),
                    ("ref_tabela", "pedido"),
                    ("ref_coluna", "loja"),
                    ("posicao", "1"),
                ]),
            ],
            ..Default::default()
        };
        let d = montar(&linhas);
        let pedido = d.tabela("public.pedido").unwrap();
        assert_eq!(
            pedido
                .colunas
                .iter()
                .map(|c| c.nome.as_str())
                .collect::<Vec<_>>(),
            ["loja", "numero"]
        );
        assert!(pedido.colunas.iter().all(|c| c.pk));
        assert!(
            d.tabela("public.item")
                .unwrap()
                .coluna("sku")
                .unwrap()
                .unico
        );
        assert!(d.tabela("public.resumo").unwrap().view);
        assert_eq!(d.ligacoes.len(), 1);
        assert_eq!(d.ligacoes[0].de_colunas, ["loja", "numero"]);
        assert_eq!(d.ligacoes[0].para, "public.pedido");
    }

    #[test]
    fn fk_sqlite_sem_campo_vai_para_a_pk() {
        let linhas = Linhas {
            tabelas: vec![l(&[("nome", "a")]), l(&[("nome", "b")])],
            colunas: vec![
                l(&[("tabela", "a"), ("nome", "id")]),
                l(&[("tabela", "b"), ("nome", "a_id")]),
            ],
            chaves: vec![l(&[
                ("tabela", "a"),
                ("coluna", "id"),
                ("tipo", "PRIMARY KEY"),
                ("restricao", "pk"),
            ])],
            fks: vec![l(&[
                ("nome", "f"),
                ("tabela", "b"),
                ("coluna", "a_id"),
                ("ref_tabela", "a"),
                ("ref_coluna", ""),
            ])],
            ..Default::default()
        };
        assert_eq!(montar(&linhas).ligacoes[0].para_colunas, ["id"]);
    }
}
// #endregion
