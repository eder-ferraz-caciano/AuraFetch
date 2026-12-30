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
    Coluna, Diagrama, Indice, Ligacao, Politica, Privilegio, Regra, Tabela, TipoUsuario,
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
    /// O inventário (tipo, esquema, nome, tabela, detalhe): tudo o que existe no banco, para o
    /// [`conferir_inventario`] dizer o que o diagrama não representa. Cada parte é uma consulta.
    pub inventario: &'static [&'static str],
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
    pub inventario: Vec<BTreeMap<String, String>>,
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
        inventario: Vec::new(),
    };
    let mut linhas = linhas;
    let mut sem_inventario = Vec::new();
    for sql in c.inventario {
        match db.query(sql, &[]) {
            Ok(l) => linhas.inventario.extend(l.iter().map(linha_em_texto)),
            Err(e) => sem_inventario.push(e.to_string()),
        }
    }
    let mut diagrama = montar(&linhas);
    for bruto in sem_inventario {
        let motivo = crate::modulos::banco::conexao::erro_conhecido(&bruto)
            .map(str::to_string)
            .unwrap_or_else(|| crate::modulos::banco::conexao::limpar_erro(&bruto));
        let minusc = bruto.to_lowercase();
        let privilegio = minusc.contains("permission denied")
            || minusc.contains("42501")
            || minusc.contains("access denied")
            || minusc.contains("command denied")
            || minusc.contains("1142")
            || minusc.contains("1227");
        diagrama.avisos.push(if privilegio {
            format!(
                "sem privilégio para ler parte do catálogo, o inventário está incompleto ({motivo})"
            )
        } else {
            format!(
                "não foi possível ler parte do catálogo, o inventário está incompleto ({motivo})"
            )
        });
    }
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
                c.padrao = mysql::normalizar(&mysql::desfazer_mojibake(&c.padrao));
                c.gerada = mysql::normalizar(&mysql::desfazer_mojibake(&c.gerada));
            }
            for r in &mut t.regras {
                r.expressao = mysql::normalizar(&mysql::desfazer_mojibake(&r.expressao));
            }
            for i in &mut t.indices {
                i.definicao = mysql::expressoes_do_indice(&i.definicao);
            }
        }
        defaults_do_show_create(db, &mut diagrama);
    }
    // O dono não vai no DDL (como o .sql do pg_dump avisa pelo OWNER TO)
    if tipo == TipoBanco::Postgres && !diagrama.tabelas.is_empty() {
        diagrama
            .avisos
            .push("dono (OWNER) dos objetos: não vai no DDL (o dono é quem roda o script)".into());
    }
    diagrama.nome = nome.to_string();
    diagrama.origem = tipo.chave().into();
    Ok(diagrama)
}

// O information_schema do MySQL é utf8mb3: o default com caractere de 4 bytes (emoji) volta
// com `?` no lugar. Nas tabelas com `?` num default, o SHOW CREATE TABLE (que escreve esse
// default em hexadecimal, sem perda) dá o valor certo
fn defaults_do_show_create(db: &Db, diagrama: &mut Diagrama) {
    for t in diagrama.tabelas.iter_mut().filter(|t| !t.view) {
        if !t.colunas.iter().any(|c| c.padrao.contains('?')) {
            continue;
        }
        let sql = format!("SHOW CREATE TABLE `{}`", t.nome.replace('`', "``"));
        let Ok(linhas) = db.query(&sql, &[]) else {
            continue;
        };
        let Some(texto) = linhas
            .first()
            .map(linha_em_texto)
            .and_then(|m| m.get("create table").cloned())
        else {
            continue;
        };
        for linha in linhas_fora_de_aspas(&texto) {
            let Some(resto) = linha.trim_start().strip_prefix('`') else {
                continue;
            };
            // O nome entre crases (`` é uma crase)
            let mut nome = String::new();
            let mut chars = resto.char_indices().peekable();
            let mut fim = None;
            while let Some((i, ch)) = chars.next() {
                if ch == '`' {
                    if chars.peek().map(|x| x.1) == Some('`') {
                        nome.push('`');
                        chars.next();
                        continue;
                    }
                    fim = Some(i + 1);
                    break;
                }
                nome.push(ch);
            }
            let Some(fim) = fim else { continue };
            let Some(hex) = resto[fim..].split(" DEFAULT 0x").nth(1).map(|h| {
                h.split(|c: char| !c.is_ascii_hexdigit())
                    .next()
                    .unwrap_or("")
            }) else {
                continue;
            };
            let bytes: Option<Vec<u8>> = (0..hex.len())
                .step_by(2)
                .map(|i| {
                    hex.get(i..i + 2)
                        .and_then(|b| u8::from_str_radix(b, 16).ok())
                })
                .collect();
            let Some(valor) = bytes.and_then(|b| String::from_utf8(b).ok()) else {
                continue;
            };
            if let Some(c) = t.colunas.iter_mut().find(|c| c.nome == nome)
                && c.padrao.contains('?')
            {
                c.padrao = format!("'{}'", valor.replace('\'', "''"));
            }
        }
    }
}

// As linhas do SHOW CREATE TABLE: a quebra dentro de um nome (`a
// b`) ou de um texto não separa
fn linhas_fora_de_aspas(texto: &str) -> Vec<String> {
    let mut saida = Vec::new();
    let mut atual = String::new();
    let mut aspas: Option<char> = None;
    let mut chars = texto.chars().peekable();
    while let Some(c) = chars.next() {
        match aspas {
            Some('\'') if c == '\\' => {
                atual.push(c);
                if let Some(x) = chars.next() {
                    atual.push(x);
                }
                continue;
            }
            Some(a) if c == a => {
                atual.push(c);
                if chars.peek() == Some(&a) {
                    atual.push(a);
                    chars.next();
                } else {
                    aspas = None;
                }
                continue;
            }
            Some(_) => {}
            None if c == '`' || c == '\'' || c == '"' => aspas = Some(c),
            None if c == '\n' => {
                saida.push(std::mem::take(&mut atual));
                continue;
            }
            None => {}
        }
        atual.push(c);
    }
    saida.push(atual);
    saida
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
            unlogged: campo(l, "unlogged") == "YES",
            particao: campo(l, "particao"),
            motor: campo(l, "motor"),
            charset: campo(l, "charset"),
            collation: campo(l, "collation"),
            particao_de: campo(l, "particao_de"),
            limites: campo(l, "limites"),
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

    // Campos na ordem do banco (um campo só uma vez, mesmo que a consulta repita a linha)
    let mut avisos = Vec::new();
    let mut colunas: Vec<&BTreeMap<String, String>> = linhas.colunas.iter().collect();
    colunas.sort_by_key(|l| campo(l, "ordem").parse::<i64>().unwrap_or(0));
    for l in colunas {
        if let Some(&i) = indice.get(&id(&campo(l, "esquema"), &campo(l, "tabela"))) {
            if tabelas[i]
                .colunas
                .iter()
                .any(|c| c.nome == campo(l, "nome"))
            {
                continue;
            }
            if campo(l, "seq_leitura") == "NO" {
                avisos.push(format!(
                    "{}.{}: sem permissão de SELECT na sequência, a posição dela não foi lida (o DDL não continua dos ids que já existem)",
                    tabelas[i].nome,
                    campo(l, "nome")
                ));
            }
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
                seq_min: campo(l, "seq_min").parse().ok(),
                seq_max: campo(l, "seq_max").parse().ok(),
                seq_cache: campo(l, "seq_cache").parse().ok(),
                seq_atual: campo(l, "seq_atual").parse().ok(),
                seq_ciclo: campo(l, "seq_ciclo") == "YES",
                ao_atualizar: campo(l, "ao_atualizar"),
                invisivel: campo(l, "invisivel") == "YES",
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
    for ((tabela, restricao), membros) in por_restricao {
        let Some(&i) = indice.get(&tabela) else {
            continue;
        };
        // Único de vários campos, ou com nome que não é o padrão (`t_c_key` no Postgres, o
        // nome do campo no MySQL): fica como restrição com nome
        let unico = !campo(membros[0], "tipo")
            .to_uppercase()
            .starts_with("PRIMARY");
        let coluna0 = campo(membros[0], "coluna");
        let padrao =
            restricao == format!("{}_{}_key", tabelas[i].nome, coluna0) || restricao == coluna0;
        if unico && (membros.len() > 1 || !padrao) {
            let mut membros = membros.clone();
            membros.sort_by_key(|l| campo(l, "posicao").parse::<i64>().unwrap_or(0));
            tabelas[i].indices.push(Indice {
                nome: restricao.clone(),
                colunas: membros.iter().map(|l| campo(l, "coluna")).collect(),
                unico: true,
                restricao: true,
                ..Default::default()
            });
            continue;
        }
        for l in &membros {
            let nome = campo(l, "coluna");
            if let Some(c) = tabelas[i].colunas.iter_mut().find(|c| c.nome == nome) {
                if campo(l, "tipo").to_uppercase().starts_with("PRIMARY") {
                    c.pk = true;
                    c.nulo = false;
                    let padrao = format!("{}_pkey", tabelas[i].nome);
                    if restricao != "PRIMARY" && super::ddl::nome_pg(&padrao) != restricao {
                        tabelas[i].pk_nome = restricao.clone();
                    }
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
            adiavel: adiavel(&campo(membros[0], "definicao")),
            completa: campo(membros[0], "definicao").contains("MATCH FULL"),
            so_campos: so_campos(&campo(membros[0], "definicao")),
            ..Default::default()
        });
    }

    // CHECK e índices de cada tabela
    for l in &linhas.regras {
        if let Some(&i) = indice.get(&id(&campo(l, "esquema"), &campo(l, "tabela"))) {
            let definicao = campo(l, "definicao");
            if campo(l, "tipo") == "x" {
                tabelas[i].exclusoes.push(Regra {
                    nome: campo(l, "nome"),
                    expressao: definicao,
                    ..Default::default()
                });
                continue;
            }
            tabelas[i].regras.push(Regra {
                nome: campo(l, "nome"),
                expressao: expressao_do_check(&definicao),
                nao_validada: campo(l, "nao_validada") == "YES",
                ..Default::default()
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
                    lista(&campo(l, "colunas"))
                },
                unico: campo(l, "unico").eq_ignore_ascii_case("YES"),
                definicao: campo(l, "definicao"),
                ..Default::default()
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
            valores: if campo(l, "tipo") == "composto" {
                Vec::new()
            } else {
                lista(&campo(l, "valores"))
            },
            base: campo(l, "base"),
            regra: campo(l, "regra"),
            nao_nulo: campo(l, "nao_nulo").eq_ignore_ascii_case("YES"),
            campos: if campo(l, "tipo") == "composto" {
                lista(&campo(l, "valores"))
                    .iter()
                    .filter_map(|c| campo_composto(c))
                    .collect()
            } else {
                Vec::new()
            },
        })
        .collect();
    for t in &mut tipos {
        if t.tipo == "composto" {
            t.valores.clear();
        }
    }
    tipos.sort_by(|a, b| {
        (a.schema.as_str(), a.nome.as_str()).cmp(&(b.schema.as_str(), b.nome.as_str()))
    });
    let mut d = Diagrama {
        versao: Diagrama::VERSAO,
        tabelas,
        ligacoes,
        tipos,
        avisos,
        ..Default::default()
    };
    // O SRID (MySQL 8) vem do inventário
    for l in linhas
        .inventario
        .iter()
        .filter(|l| campo(l, "tipo") == "srid")
    {
        if let Some(t) = d
            .tabelas
            .iter_mut()
            .find(|t| t.schema == campo(l, "esquema") && t.nome == campo(l, "tabela"))
            && let Some(c) = t.colunas.iter_mut().find(|c| c.nome == campo(l, "nome"))
        {
            c.srid = campo(l, "detalhe");
        }
    }
    aplicar_inventario(&mut d, &linhas.inventario);
    let faltas = conferir_inventario(&d, &linhas.inventario);
    d.avisos.extend(faltas);
    d
}

/// Os tipos do inventário que o [`aplicar_inventario`] leva ao diagrama (não viram aviso
/// quando a tabela dona foi lida).
const APLICADOS: &[&str] = &[
    "segurança por linha",
    "herança",
    "campo herdado",
    "restrição herdada",
    "armazenamento",
    "compressão",
    "privilégio",
    "privilégio de campo",
    "comentário de índice",
    "comentário de restrição",
    "política",
    "extensão",
    "índice invisível",
];

// O que o diagrama guarda e vem do inventário: RLS e políticas, herança, STORAGE/COMPRESSION,
// privilégios, comentários de índice e de restrição, extensões
fn aplicar_inventario(d: &mut Diagrama, inventario: &[BTreeMap<String, String>]) {
    let campo = |l: &BTreeMap<String, String>, k: &str| l.get(k).cloned().unwrap_or_default();
    let mut herancas: Vec<(String, String, String, i64)> = Vec::new();
    for l in inventario {
        let (tipo, esquema, nome, dono, detalhe) = (
            campo(l, "tipo"),
            campo(l, "esquema"),
            campo(l, "nome"),
            campo(l, "tabela"),
            campo(l, "detalhe"),
        );
        if tipo == "schema" {
            d.schemas.push(nome);
            continue;
        }
        // A FK NOT VALID: o DDL do Postgres a mantém assim
        if tipo == "restrição f" && detalhe == "not valid" {
            for g in d
                .ligacoes
                .iter_mut()
                .filter(|g| !g.inferida && g.nome == nome)
            {
                g.nao_validada = true;
            }
        }
        if tipo == "extensão" {
            d.extensoes.push(if esquema.is_empty() {
                nome
            } else {
                format!("{esquema}.{nome}")
            });
            continue;
        }
        if tipo == "herança" {
            herancas.push((esquema, dono, nome, detalhe.parse().unwrap_or(0)));
            continue;
        }
        if tipo == "view materializada" {
            if let Some(v) = d
                .tabelas
                .iter_mut()
                .find(|t| t.view && t.nome == nome && t.schema == esquema)
            {
                v.materializada = true;
            }
            continue;
        }
        let Some(t) = d
            .tabelas
            .iter_mut()
            .find(|t| t.nome == dono && t.schema == esquema && !t.view)
        else {
            continue;
        };
        let partes: Vec<&str> = detalhe.split('\u{1f}').collect();
        let parte = |i: usize| partes.get(i).copied().unwrap_or("").to_string();
        match tipo.as_str() {
            "segurança por linha" => {
                t.rls = detalhe.contains("ligada");
                t.rls_forcada = detalhe.contains("forçada");
            }
            "campo herdado" => {
                if let Some(c) = t.colunas.iter_mut().find(|c| c.nome == nome) {
                    c.herdada = true;
                }
            }
            "restrição herdada" => {
                if let Some(r) = t.regras.iter_mut().find(|r| r.nome == nome) {
                    r.herdada = true;
                }
            }
            "armazenamento" => {
                if let Some(c) = t.colunas.iter_mut().find(|c| c.nome == nome) {
                    c.armazenamento = detalhe;
                }
            }
            "compressão" => {
                if let Some(c) = t.colunas.iter_mut().find(|c| c.nome == nome) {
                    c.compressao = detalhe;
                }
            }
            "privilégio" => t.privilegios.push(Privilegio {
                papel: parte(0),
                privilegio: nome,
                coluna: String::new(),
                repassa: parte(1) == "YES",
            }),
            "privilégio de campo" => t.privilegios.push(Privilegio {
                papel: parte(0),
                privilegio: parte(1),
                coluna: nome,
                repassa: parte(2) == "YES",
            }),
            "comentário de índice" => {
                if let Some(i) = t.indices.iter_mut().find(|i| i.nome == nome) {
                    i.comentario = detalhe;
                }
            }
            "índice invisível" => {
                if let Some(i) = t.indices.iter_mut().find(|i| i.nome == nome) {
                    i.invisivel = true;
                } else if let Some(c) = t.colunas.iter_mut().find(|c| c.unico && c.nome == nome) {
                    // O único de um campo (o MySQL dá o nome do campo) invisível: vira restrição
                    // com nome, que leva o INVISIBLE
                    c.unico = false;
                    let coluna = c.nome.clone();
                    t.indices.push(Indice {
                        nome,
                        colunas: vec![coluna],
                        unico: true,
                        restricao: true,
                        invisivel: true,
                        ..Default::default()
                    });
                }
            }
            "comentário de restrição" => {
                let id = t.id();
                let pk = if t.pk_nome.is_empty() {
                    super::ddl::nome_pg(&format!("{}_pkey", t.nome))
                } else {
                    t.pk_nome.clone()
                };
                if nome == pk && t.colunas.iter().any(|c| c.pk) {
                    t.pk_comentario = detalhe;
                } else if let Some(r) = t.regras.iter_mut().find(|r| r.nome == nome) {
                    r.comentario = detalhe;
                } else if let Some(r) = t.exclusoes.iter_mut().find(|r| r.nome == nome) {
                    r.comentario = detalhe;
                } else if let Some(i) = t.indices.iter_mut().find(|i| i.nome == nome) {
                    i.comentario = detalhe;
                } else if let Some(g) = d.ligacoes.iter_mut().find(|g| g.nome == nome && g.de == id)
                {
                    g.comentario = detalhe;
                }
            }
            "política" => t.politicas.push(Politica {
                nome,
                restritiva: parte(0) == "RESTRICTIVE",
                comando: parte(1),
                papeis: parte(2)
                    .split('\u{1e}')
                    .filter(|p| !p.is_empty())
                    .map(str::to_string)
                    .collect(),
                usando: parte(3),
                verificacao: parte(4),
            }),
            _ => {}
        }
    }
    herancas.sort_by_key(|h| h.3);
    for (esquema, dono, mae, _) in herancas {
        if let Some(t) = d
            .tabelas
            .iter_mut()
            .find(|t| t.nome == dono && t.schema == esquema)
        {
            t.herda.push(mae);
        }
    }
    d.extensoes.sort();
    for t in &mut d.tabelas {
        t.politicas.sort_by(|a, b| a.nome.cmp(&b.nome));
        t.privilegios.sort_by(|a, b| {
            (&a.papel, &a.coluna, &a.privilegio).cmp(&(&b.papel, &b.coluna, &b.privilegio))
        });
    }
}

// Um campo do tipo composto: `nome tipo` (o nome como o quote_ident devolve)
fn campo_composto(linha: &str) -> Option<Coluna> {
    let linha = linha.trim();
    let (nome, tipo) = if let Some(resto) = linha.strip_prefix('"') {
        let mut nome = String::new();
        let mut chars = resto.char_indices().peekable();
        let mut fim = None;
        while let Some((i, c)) = chars.next() {
            if c == '"' {
                if chars.peek().map(|p| p.1) == Some('"') {
                    nome.push('"');
                    chars.next();
                } else {
                    fim = Some(i + 1);
                    break;
                }
            } else {
                nome.push(c);
            }
        }
        (nome, resto[fim?..].trim().to_string())
    } else {
        let (n, t) = linha.split_once(' ')?;
        (n.to_string(), t.trim().to_string())
    };
    (!nome.is_empty() && !tipo.is_empty()).then(|| Coluna {
        nome,
        tipo,
        nulo: true,
        ..Default::default()
    })
}

// A FK adiável, pelo texto do pg_get_constraintdef
fn adiavel(definicao: &str) -> String {
    if definicao.contains("INITIALLY DEFERRED") {
        "DEFERRABLE INITIALLY DEFERRED".into()
    } else if definicao.contains(" DEFERRABLE") && !definicao.contains("NOT DEFERRABLE") {
        "DEFERRABLE".into()
    } else {
        String::new()
    }
}

// `ON DELETE SET NULL (b)`: os campos entre parênteses
fn so_campos(definicao: &str) -> Vec<String> {
    for acao in ["ON DELETE SET NULL (", "ON DELETE SET DEFAULT ("] {
        if let Some(i) = definicao.find(acao) {
            let resto = &definicao[i + acao.len()..];
            if let Some(f) = resto.find(')') {
                return resto[..f]
                    .split(',')
                    .map(|c| c.trim().trim_matches('"').replace("\"\"", "\""))
                    .filter(|c| !c.is_empty())
                    .collect();
            }
        }
    }
    Vec::new()
}

/// O que o inventário do banco tem e o diagrama não representa: um aviso por tipo de objeto,
/// com os nomes (o que ninguém previu também aparece: o tipo vem do catálogo).
pub fn conferir_inventario(d: &Diagrama, inventario: &[BTreeMap<String, String>]) -> Vec<String> {
    let campo = |l: &BTreeMap<String, String>, k: &str| l.get(k).cloned().unwrap_or_default();
    let tabela = |esquema: &str, nome: &str| {
        d.tabelas
            .iter()
            .find(|t| t.nome == nome && (t.schema == esquema || esquema.is_empty()))
    };
    let mut faltas: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for l in inventario {
        let (tipo, esquema, nome, dono, detalhe) = (
            campo(l, "tipo"),
            campo(l, "esquema"),
            campo(l, "nome"),
            campo(l, "tabela"),
            campo(l, "detalhe"),
        );
        let qualificado = if dono.is_empty() {
            nome.clone()
        } else {
            format!("{dono}.{nome}")
        };
        let da_tabela = || tabela(&esquema, &dono);
        let falta: Option<String> = match tipo.as_str() {
            "srid" | "tipo multirange" => None,
            // O schema vai no DDL (CREATE SCHEMA): só falta se o diagrama não o tem
            "schema" => (!d.schemas.contains(&nome)).then(|| "schemas sem tabela (não vão no DDL)".into()),
            "privilégio faltando" => Some(
                "sem privilégio para ver, o inventário está incompleto (o que existir disso não aparece no aviso)".into(),
            ),
            // O que o montar aplicou: só falta quando a tabela dona não foi lida (ou é view)
            t if APLICADOS.contains(&t) => {
                let aplicado = match t {
                    "extensão" | "herança" => true,
                    "comentário de restrição" if dono.is_empty() => false,
                    _ => d.tabelas.iter().any(|x| x.nome == dono && x.schema == esquema && !x.view),
                };
                (!aplicado).then(|| format!("{t}: o diagrama não guarda (não vão no DDL)"))
            }
            "tabela" => match tabela(&esquema, &nome) {
                None => Some("tabelas que não foram lidas".into()),
                Some(t) if detalhe == "particionada" && t.particao.is_empty() => {
                    Some("particionamentos que não foram lidos".into())
                }
                Some(t) if detalhe == "partição" && t.particao_de.is_empty() => {
                    Some("partições que não foram lidas".into())
                }
                Some(t) if detalhe == "unlogged" && !t.unlogged => {
                    Some("UNLOGGED que não foi lido".into())
                }
                _ => None,
            },
            "view" | "view materializada" => tabela(&esquema, &nome)
                .is_none()
                .then(|| {
                    if tipo == "view" {
                        "views que não foram lidas".to_string()
                    } else {
                        "views materializadas que não foram lidas".to_string()
                    }
                }),
            "tabela externa" => {
                Some("tabelas externas (FOREIGN TABLE), que saem como tabela comum".into())
            }
            "sequência" => {
                let usada = d.tabelas.iter().any(|t| {
                    (t.nome == dono) || t.colunas.iter().any(|c| c.padrao.contains(&nome))
                });
                (!usada).then(|| "sequências que nenhum campo usa (não vão no DDL)".into())
            }
            "tipo composto" | "enum" | "domínio" => (!d
                .tipos
                .iter()
                .any(|t| t.nome == nome && (t.schema == esquema || t.schema.is_empty())))
            .then(|| format!("{tipo}s que não foram lidos")),
            "índice" => (!da_tabela().is_some_and(|t| t.indices.iter().any(|i| i.nome == nome)))
                .then(|| "índices que não foram lidos".into()),
            "restrição p" => (!da_tabela().is_some_and(|t| t.colunas.iter().any(|c| c.pk)))
                .then(|| "chaves primárias que não foram lidas".into()),
            "restrição u" => (!da_tabela().is_some_and(|t| {
                t.indices.iter().any(|i| i.nome == nome)
                    || t.colunas.iter().any(|c| {
                        c.unico && (nome == c.nome || nome == format!("{}_{}_key", t.nome, c.nome))
                    })
            }))
            .then(|| "restrições UNIQUE que não foram lidas".into()),
            "restrição f" => (!d.ligacoes.iter().any(|g| !g.inferida && g.nome == nome))
                .then(|| "FKs que não foram lidas".into()),
            "restrição c" => {
                match da_tabela().and_then(|t| t.regras.iter().find(|r| r.nome == nome)) {
                    None => Some("CHECKs que não foram lidas".into()),
                    _ => None,
                }
            }
            "restrição x" => (!da_tabela()
                .is_some_and(|t| t.exclusoes.iter().any(|r| r.nome == nome)))
            .then(|| "restrições EXCLUDE que não foram lidas".into()),
            "restrição n" => None,
            outro => Some(format!("{outro}: o diagrama não guarda (não vão no DDL)")),
        };
        if let Some(f) = falta {
            faltas.entry(f).or_default().push(qualificado);
        }
    }
    faltas
        .into_iter()
        .map(|(o_que, mut nomes)| {
            nomes.sort();
            nomes.dedup();
            // A lista longa para nos primeiros, com "e mais N" (um aviso não vira uma página)
            const ATE: usize = 50;
            if nomes.len() > ATE {
                let resto = nomes.len() - ATE;
                nomes.truncate(ATE);
                nomes.push(format!("e mais {resto}"));
            }
            format!("{o_que}: {}", nomes.join(", "))
        })
        .collect()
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
                    ("restricao", "item_sku_key"),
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

// Uma lista do catálogo: um array JSON (o nome pode ter quebra de linha, `;` e aspas); o texto
// de uma linha por item fica para os catálogos que não montam JSON
fn lista(texto: &str) -> Vec<String> {
    if texto.trim_start().starts_with('[') {
        if let Ok(v) = serde_json::from_str::<Vec<Option<String>>>(texto) {
            return v.into_iter().flatten().collect();
        }
    }
    texto.lines().map(str::to_string).collect()
}
