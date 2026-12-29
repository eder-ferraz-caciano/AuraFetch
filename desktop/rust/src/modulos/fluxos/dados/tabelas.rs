//! As tabelas do projeto, com campos e índices.

use aylis::db::Db;

use super::erro;
use crate::modulos::fluxos::modelo::{Campo, Indice, Tabela};

// #region Consultas
// As tabelas do projeto, pelo nome, com campos (na ordem) e índices
pub fn listar(db: &Db, projeto: i64) -> Result<Vec<Tabela>, String> {
    let linhas = db
        .query("select id, schema_nome, nome, descricao from tabela where projeto_id = :p order by nome collate nocase", &[("p", &projeto)])
        .map_err(erro)?;
    let campos = db
        .query(
            "select c.id, c.tabela_id, c.nome, c.tipo, c.pk, c.nulo, c.padrao, c.descricao, c.fk_tabela, c.fk_campo
             from campo c join tabela t on t.id = c.tabela_id where t.projeto_id = :p order by c.tabela_id, c.ordem, c.id",
            &[("p", &projeto)],
        )
        .map_err(erro)?;
    let indices = db
        .query("select i.tabela_id, i.nome, i.unico, i.campos from indice i join tabela t on t.id = i.tabela_id where t.projeto_id = :p order by i.id", &[("p", &projeto)])
        .map_err(erro)?;
    let mut tabelas = Vec::with_capacity(linhas.len());
    for l in &linhas {
        let id: i64 = l.get("id").map_err(erro)?;
        let mut t = Tabela {
            id,
            schema: l.get("schema_nome").map_err(erro)?,
            nome: l.get("nome").map_err(erro)?,
            descricao: l.get("descricao").map_err(erro)?,
            ..Default::default()
        };
        for c in campos
            .iter()
            .filter(|c| c.get::<i64>("tabela_id").ok() == Some(id))
        {
            t.campos.push(Campo {
                id: c.get("id").map_err(erro)?,
                nome: c.get("nome").map_err(erro)?,
                tipo: c.get("tipo").map_err(erro)?,
                pk: c.get("pk").map_err(erro)?,
                nulo: c.get("nulo").map_err(erro)?,
                padrao: c.get("padrao").map_err(erro)?,
                descricao: c.get("descricao").map_err(erro)?,
                fk_tabela: c.get("fk_tabela").map_err(erro)?,
                fk_campo: c.get("fk_campo").map_err(erro)?,
            });
        }
        for i in indices
            .iter()
            .filter(|i| i.get::<i64>("tabela_id").ok() == Some(id))
        {
            let campos: String = i.get("campos").map_err(erro)?;
            t.indices.push(Indice {
                nome: i.get("nome").map_err(erro)?,
                unico: i.get("unico").map_err(erro)?,
                campos: campos
                    .split(',')
                    .map(str::trim)
                    .filter(|c| !c.is_empty())
                    .map(String::from)
                    .collect(),
            });
        }
        tabelas.push(t);
    }
    Ok(tabelas)
}

// O id da tabela pelo nome
pub fn id_por_nome(db: &Db, projeto: i64, nome: &str) -> Result<Option<i64>, String> {
    db.value(
        "select id from tabela where projeto_id = :p and nome = :n",
        &[("p", &projeto), ("n", &nome)],
    )
    .map_err(erro)
}
// #endregion

// #region Gravação
// Confere o nome de tabela ou campo (letras, números, _ e $; até 120)
pub fn validar_nome(nome: &str, o_que: &str) -> Result<(), String> {
    let n = nome.trim();
    if n.is_empty() {
        return Err(format!("Dê um nome ao {o_que}."));
    }
    if n.chars().count() > 120 {
        return Err(format!("O nome do {o_que} passa de 120 caracteres."));
    }
    if !n
        .chars()
        .all(|c| c.is_alphanumeric() || c == '_' || c == '$')
    {
        return Err(format!(
            "O nome do {o_que} \"{n}\" só pode ter letras, números, _ e $."
        ));
    }
    Ok(())
}

// Cria uma tabela com os campos e índices (numa transação)
pub fn criar(db: &Db, projeto: i64, tabela: &Tabela) -> Result<i64, String> {
    validar_nome(&tabela.nome, "tabela")?;
    db.transaction(|db| -> Result<i64, String> {
        let id: i64 = db
            .value(
                "insert into tabela (projeto_id, schema_nome, nome, descricao) values (:p, :s, :n, :d) returning id",
                &[("p", &projeto), ("s", &tabela.schema.trim()), ("n", &tabela.nome.trim()), ("d", &tabela.descricao.trim())],
            )
            .map_err(erro)?;
        gravar_campos(db, id, &tabela.campos)?;
        gravar_indices(db, id, &tabela.indices)?;
        Ok(id)
    })
}

// Troca a tabela inteira (nome, descrição, campos, índices); as FKs que apontavam para o nome
// antigo acompanham, e as operações das ações também
pub fn salvar(db: &Db, projeto: i64, id: i64, tabela: &Tabela) -> Result<(), String> {
    validar_nome(&tabela.nome, "tabela")?;
    db.transaction(|db| -> Result<(), String> {
        let antigo: Option<String> = db.value("select nome from tabela where id = :id and projeto_id = :p", &[("id", &id), ("p", &projeto)]).map_err(erro)?;
        let Some(antigo) = antigo else { return Err("A tabela não existe mais.".into()) };
        let novo = tabela.nome.trim();
        db.execute("update tabela set schema_nome = :s, nome = :n, descricao = :d where id = :id", &[("s", &tabela.schema.trim()), ("n", &novo), ("d", &tabela.descricao.trim()), ("id", &id)])
            .map_err(erro)?;
        if antigo != novo {
            db.execute(
                "update campo set fk_tabela = :novo where fk_tabela = :antigo and tabela_id in (select id from tabela where projeto_id = :p)",
                &[("novo", &novo), ("antigo", &antigo), ("p", &projeto)],
            )
            .map_err(erro)?;
            db.execute(
                "update operacao set tabela = :novo where tabela = :antigo and acao_id in (select id from acao where projeto_id = :p)",
                &[("novo", &novo), ("antigo", &antigo), ("p", &projeto)],
            )
            .map_err(erro)?;
        }
        db.execute("delete from campo where tabela_id = :id", &[("id", &id)]).map_err(erro)?;
        db.execute("delete from indice where tabela_id = :id", &[("id", &id)]).map_err(erro)?;
        gravar_campos(db, id, &tabela.campos)?;
        gravar_indices(db, id, &tabela.indices)?;
        // As operações sobre campos que saíram deixam de existir
        db.execute(
            "delete from operacao where tabela = :t and campo <> '' and acao_id in (select id from acao where projeto_id = :p)
             and campo not in (select nome from campo where tabela_id = :id)",
            &[("t", &novo), ("p", &projeto), ("id", &id)],
        )
        .map_err(erro)?;
        Ok(())
    })
}

// Apaga a tabela, as operações que a citam e as FKs que apontavam para ela
pub fn apagar(db: &Db, projeto: i64, nome: &str) -> Result<(), String> {
    db.transaction(|db| -> Result<(), String> {
        db.execute("delete from operacao where tabela = :n and acao_id in (select id from acao where projeto_id = :p)", &[("n", &nome), ("p", &projeto)]).map_err(erro)?;
        db.execute(
            "update campo set fk_tabela = '', fk_campo = '' where fk_tabela = :n and tabela_id in (select id from tabela where projeto_id = :p)",
            &[("n", &nome), ("p", &projeto)],
        )
        .map_err(erro)?;
        db.execute("delete from tabela where projeto_id = :p and nome = :n", &[("p", &projeto), ("n", &nome)]).map_err(erro)?;
        Ok(())
    })
}

// Os campos, na ordem dada (nome repetido é recusado)
fn gravar_campos(db: &Db, tabela: i64, campos: &[Campo]) -> Result<(), String> {
    let mut vistos = std::collections::HashSet::new();
    for (ordem, c) in campos.iter().enumerate() {
        validar_nome(&c.nome, "campo")?;
        if !vistos.insert(c.nome.trim().to_lowercase()) {
            return Err(format!("O campo \"{}\" aparece duas vezes.", c.nome.trim()));
        }
        db.execute(
            "insert into campo (tabela_id, ordem, nome, tipo, pk, nulo, padrao, descricao, fk_tabela, fk_campo)
             values (:t, :o, :n, :tipo, :pk, :nulo, :padrao, :d, :fkt, :fkc)",
            &[
                ("t", &tabela),
                ("o", &(ordem as i64)),
                ("n", &c.nome.trim()),
                ("tipo", &c.tipo.trim()),
                ("pk", &c.pk),
                ("nulo", &(c.nulo && !c.pk)),
                ("padrao", &c.padrao.trim()),
                ("d", &c.descricao.trim()),
                ("fkt", &c.fk_tabela.trim()),
                ("fkc", &c.fk_campo.trim()),
            ],
        )
        .map_err(erro)?;
    }
    Ok(())
}

// Os índices
fn gravar_indices(db: &Db, tabela: i64, indices: &[Indice]) -> Result<(), String> {
    for i in indices {
        db.execute(
            "insert into indice (tabela_id, nome, unico, campos) values (:t, :n, :u, :c)",
            &[
                ("t", &tabela),
                ("n", &i.nome.trim()),
                ("u", &i.unico),
                ("c", &i.campos.join(",")),
            ],
        )
        .map_err(erro)?;
    }
    Ok(())
}
// #endregion
