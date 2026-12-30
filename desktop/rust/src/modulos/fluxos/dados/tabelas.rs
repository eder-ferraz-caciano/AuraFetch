//! As tabelas do projeto, com campos e índices.

use aylis::db::Db;

use super::erro;
use crate::modulos::fluxos::modelo::{Campo, Indice, Tabela};

// #region Consultas
// As tabelas do projeto, pelo nome, com campos (na ordem) e índices
pub fn listar(db: &Db, projeto: i64) -> Result<Vec<Tabela>, String> {
    let linhas = db
        .query(
            "select t.id, t.schema_nome, t.nome, t.descricao, coalesce(a.nome, '') as area
             from tabela t left join area a on a.id = t.area_id
             where t.projeto_id = :p order by t.nome collate nocase",
            &[("p", &projeto)],
        )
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
            area: l.get("area").map_err(erro)?,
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
    // "tabela" é feminino; "campo" e "índice", masculinos
    let (ao, do_) = if o_que == "tabela" {
        ("à", "da")
    } else {
        ("ao", "do")
    };
    let n = nome.trim();
    if n.is_empty() {
        return Err(format!("Dê um nome {ao} {o_que}."));
    }
    if n.chars().count() > 120 {
        return Err(format!("O nome {do_} {o_que} passa de 120 caracteres."));
    }
    if !n
        .chars()
        .all(|c| c.is_alphanumeric() || c == '_' || c == '$')
    {
        return Err(format!(
            "O nome {do_} {o_que} \"{n}\" só pode ter letras, números, _ e $."
        ));
    }
    Ok(())
}

// Cria uma tabela com os campos e índices (numa transação)
pub fn criar(db: &Db, projeto: i64, tabela: &Tabela) -> Result<i64, String> {
    validar_nome(&tabela.nome, "tabela")?;
    db.transaction(|db| -> Result<i64, String> {
        nome_livre(db, projeto, &tabela.nome, 0)?;
        let id: i64 = db
            .value(
                "insert into tabela (projeto_id, schema_nome, nome, descricao) values (:p, :s, :n, :d) returning id",
                &[("p", &projeto), ("s", &tabela.schema.trim()), ("n", &tabela.nome.trim()), ("d", &tabela.descricao.trim())],
            )
            .map_err(erro)?;
        gravar_campos(db, id, &tabela.campos)?;
        gravar_indices(db, id, &tabela.indices)?;
        if !tabela.area.trim().is_empty() {
            super::areas::mover_tabelas(db, projeto, &[tabela.nome.trim().to_string()], &tabela.area)?;
        }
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
        nome_livre(db, projeto, novo, id)?;
        recusar_campos_em_uso(db, projeto, id, &antigo, &tabela.campos)?;
        // A FK da tabela para ela mesma acompanha o nome novo
        let campos: Vec<Campo> = tabela
            .campos
            .iter()
            .cloned()
            .map(|mut c| {
                if c.fk_tabela.trim() == antigo {
                    c.fk_tabela = novo.to_string();
                }
                c
            })
            .collect();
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
        gravar_campos(db, id, &campos)?;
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

// Recusa outra tabela com o mesmo nome, sem diferença de maiúsculas (`id`: a própria)
fn nome_livre(db: &Db, projeto: i64, nome: &str, id: i64) -> Result<(), String> {
    let outra: Option<String> = db
        .value(
            "select nome from tabela where projeto_id = :p and lower(nome) = lower(:n) and id <> :id",
            &[("p", &projeto), ("n", &nome.trim()), ("id", &id)],
        )
        .map_err(erro)?;
    match outra {
        Some(o) => Err(format!(
            "Já existe a tabela \"{o}\" (nomes não diferem só por maiúsculas)."
        )),
        None => Ok(()),
    }
}

// Recusa tirar um campo que uma ação usa ou que uma FK de outra tabela aponta: sem isso, a
// operação e a ligação sumiriam sem aviso
fn recusar_campos_em_uso(
    db: &Db,
    projeto: i64,
    id: i64,
    nome: &str,
    campos: &[Campo],
) -> Result<(), String> {
    let ficam: Vec<String> = campos.iter().map(|c| c.nome.trim().to_string()).collect();
    let atuais = db
        .query(
            "select nome, pk from campo where tabela_id = :id",
            &[("id", &id)],
        )
        .map_err(erro)?;
    let mut usos: Vec<String> = Vec::new();
    for r in &atuais {
        let campo: String = r.get("nome").map_err(erro)?;
        let pk: bool = r.get("pk").map_err(erro)?;
        if ficam.contains(&campo) {
            continue;
        }
        let acoes = db
            .query(
                "select distinct a.nome, o.operacao from operacao o join acao a on a.id = o.acao_id
                 where a.projeto_id = :p and o.tabela = :t and o.campo = :c order by a.nome",
                &[("p", &projeto), ("t", &nome), ("c", &campo)],
            )
            .map_err(erro)?;
        for a in &acoes {
            let acao: String = a.get("nome").map_err(erro)?;
            let op: String = a.get("operacao").map_err(erro)?;
            usos.push(format!("{nome}.{campo}: {op} da ação \"{acao}\""));
        }
        let fks = db
            .query(
                "select t.nome as tabela, c.nome as campo from campo c join tabela t on t.id = c.tabela_id
                 where t.projeto_id = :p and t.id <> :id and c.fk_tabela = :t
                   and (c.fk_campo = :c or (c.fk_campo = '' and :pk))
                 order by t.nome, c.nome",
                &[("p", &projeto), ("id", &id), ("t", &nome), ("c", &campo), ("pk", &pk)],
            )
            .map_err(erro)?;
        for f in &fks {
            let t: String = f.get("tabela").map_err(erro)?;
            let c: String = f.get("campo").map_err(erro)?;
            usos.push(format!("{nome}.{campo}: FK de {t}.{c}"));
        }
    }
    if usos.is_empty() {
        return Ok(());
    }
    Err(format!(
        "Esses campos ainda são usados; tire as referências antes de removê-los:\n{}",
        usos.join("\n")
    ))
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
        validar_tipo(&c.nome, &c.tipo)?;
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

// O tipo do campo: letras, números, espaço, _ . e tamanhos entre parênteses sem negativos
pub fn validar_tipo(campo: &str, tipo: &str) -> Result<(), String> {
    let t = tipo.trim();
    let ok = t.chars().count() <= 60
        && t.chars()
            .all(|c| c.is_alphanumeric() || " _.,()[]".contains(c))
        && t.matches('(').count() == t.matches(')').count();
    if ok {
        Ok(())
    } else {
        Err(format!(
            "O tipo \"{t}\" do campo \"{}\" não é válido (ex.: integer, varchar(80), numeric(8,2)).",
            campo.trim()
        ))
    }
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

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;
    use crate::modulos::fluxos::dados::{projetos, teste::banco_temporario};
    use crate::modulos::fluxos::seed;

    // O exemplo gravado num banco novo: (banco, projeto)
    fn exemplo() -> (crate::modulos::fluxos::dados::Banco, i64) {
        let banco = banco_temporario("tabelas");
        let id = seed::gravar(&banco.db().unwrap(), &seed::exemplo()).unwrap();
        (banco, id)
    }

    #[test]
    fn tirar_campo_usado_por_acao_ou_fk_e_recusado() {
        let (banco, p) = exemplo();
        let db = banco.db().unwrap();
        let raca = projetos::carregar(&db, p)
            .unwrap()
            .tabela("raca")
            .cloned()
            .unwrap();
        let sem_id = Tabela {
            campos: raca
                .campos
                .iter()
                .filter(|c| c.nome != "id")
                .cloned()
                .collect(),
            ..raca.clone()
        };
        let e = salvar(&db, p, raca.id, &sem_id).unwrap_err();
        assert!(e.contains("FK de animal.raca_id"), "{e}");
        // Nada mudou
        let depois = projetos::carregar(&db, p).unwrap();
        assert!(depois.tabela("raca").unwrap().campo("id").is_some());
    }

    #[test]
    fn renomear_leva_junto_a_fk_para_si_mesma_e_recusa_nome_repetido_na_caixa() {
        let (banco, p) = exemplo();
        let db = banco.db().unwrap();
        let animal = projetos::carregar(&db, p)
            .unwrap()
            .tabela("animal")
            .cloned()
            .unwrap();
        let novo = Tabela {
            nome: "animais".into(),
            ..animal.clone()
        };
        salvar(&db, p, animal.id, &novo).unwrap();
        let depois = projetos::carregar(&db, p).unwrap();
        assert_eq!(
            depois
                .tabela("animais")
                .unwrap()
                .campo("mae_id")
                .unwrap()
                .fk_tabela,
            "animais"
        );
        let e = criar(
            &db,
            p,
            &Tabela {
                id: 0,
                nome: "LOTE".into(),
                ..novo
            },
        )
        .unwrap_err();
        assert!(e.contains("lote"), "{e}");
    }

    #[test]
    fn tipo_invalido_e_recusado() {
        assert!(validar_tipo("v", "varchar(-5)").is_err());
        assert!(validar_tipo("v", "numeric(8,2)").is_ok());
        assert!(validar_tipo("v", "timestamp with time zone").is_ok());
    }
}
// #endregion
