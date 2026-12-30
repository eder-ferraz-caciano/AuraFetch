//! Os fluxos (com os passos) e as ações (com as operações por tabela e campo).

use aylis::db::Db;

use super::erro;
use crate::modulos::fluxos::modelo::{Acao, Fluxo, Operacao, OperacaoAcao, Passo};

// Recusa outro item com o mesmo nome sem diferença de maiúsculas (`id`: o próprio)
fn nome_livre(
    db: &Db,
    tabela: &str,
    o_que: &str,
    projeto: i64,
    nome: &str,
    id: i64,
) -> Result<(), String> {
    let outro: Option<String> = db
        .value(
            &format!("select nome from {tabela} where projeto_id = :p and lower(nome) = lower(:n) and id <> :id"),
            &[("p", &projeto), ("n", &nome.trim()), ("id", &id)],
        )
        .map_err(erro)?;
    match outro {
        Some(o) => Err(format!(
            "Já existe {o_que} \"{o}\" (nomes não diferem só por maiúsculas)."
        )),
        None => Ok(()),
    }
}

// #region Fluxos
// Os fluxos do projeto, com os passos na ordem
pub fn listar_fluxos(db: &Db, projeto: i64) -> Result<Vec<Fluxo>, String> {
    let linhas = db.query("select id, nome, descricao from fluxo where projeto_id = :p order by nome collate nocase", &[("p", &projeto)]).map_err(erro)?;
    let passos = db
        .query(
            "select s.id, s.fluxo_id, s.ordem, s.nome, s.acao_id from passo s join fluxo f on f.id = s.fluxo_id
             where f.projeto_id = :p order by s.fluxo_id, s.ordem, s.id",
            &[("p", &projeto)],
        )
        .map_err(erro)?;
    let mut fluxos = Vec::new();
    for l in &linhas {
        let id: i64 = l.get("id").map_err(erro)?;
        let mut f = Fluxo {
            id,
            nome: l.get("nome").map_err(erro)?,
            descricao: l.get("descricao").map_err(erro)?,
            passos: Vec::new(),
        };
        for s in passos
            .iter()
            .filter(|s| s.get::<i64>("fluxo_id").ok() == Some(id))
        {
            f.passos.push(Passo {
                id: s.get("id").map_err(erro)?,
                ordem: s.get("ordem").map_err(erro)?,
                nome: s.get("nome").map_err(erro)?,
                acao_id: s.get("acao_id").map_err(erro)?,
            });
        }
        fluxos.push(f);
    }
    Ok(fluxos)
}

// Cria um fluxo vazio
pub fn criar_fluxo(db: &Db, projeto: i64, nome: &str, descricao: &str) -> Result<i64, String> {
    if nome.trim().is_empty() {
        return Err("Dê um nome ao fluxo.".into());
    }
    nome_livre(db, "fluxo", "o fluxo", projeto, nome, 0)?;
    db.value(
        "insert into fluxo (projeto_id, nome, descricao) values (:p, :n, :d) returning id",
        &[
            ("p", &projeto),
            ("n", &nome.trim()),
            ("d", &descricao.trim()),
        ],
    )
    .map_err(erro)
}

// Troca nome, descrição e passos do fluxo (as ações precisam ser do mesmo projeto)
pub fn salvar_fluxo(db: &Db, projeto: i64, fluxo: &Fluxo) -> Result<(), String> {
    if fluxo.nome.trim().is_empty() {
        return Err("Dê um nome ao fluxo.".into());
    }
    db.transaction(|db| -> Result<(), String> {
        nome_livre(db, "fluxo", "o fluxo", projeto, &fluxo.nome, fluxo.id)?;
        if let Some(i) = fluxo
            .passos
            .iter()
            .position(|p| p.acao_id.is_none() && p.nome.trim().is_empty())
        {
            return Err(format!(
                "O passo {} está vazio (sem ação e sem nome).",
                i + 1
            ));
        }
        let n = db
            .execute(
                "update fluxo set nome = :n, descricao = :d where id = :id and projeto_id = :p",
                &[
                    ("n", &fluxo.nome.trim()),
                    ("d", &fluxo.descricao.trim()),
                    ("id", &fluxo.id),
                    ("p", &projeto),
                ],
            )
            .map_err(erro)?;
        if n == 0 {
            return Err("O fluxo não existe mais.".into());
        }
        // Os ids dos passos ficam (o layout guarda a posição pelo id): o passo sem id pega o
        // do passo antigo na mesma ordem
        let antigos: Vec<i64> = db
            .query(
                "select id from passo where fluxo_id = :f order by ordem, id",
                &[("f", &fluxo.id)],
            )
            .map_err(erro)?
            .iter()
            .map(|r| r.get::<i64>("id"))
            .collect::<Result<_, _>>()
            .map_err(erro)?;
        let mut usados: Vec<i64> = fluxo
            .passos
            .iter()
            .map(|p| p.id)
            .filter(|id| antigos.contains(id))
            .collect();
        db.execute("delete from passo where fluxo_id = :f", &[("f", &fluxo.id)])
            .map_err(erro)?;
        for (ordem, p) in fluxo.passos.iter().enumerate() {
            let id = if antigos.contains(&p.id) {
                Some(p.id)
            } else {
                let livre = antigos
                    .get(ordem)
                    .copied()
                    .filter(|a| !usados.contains(a));
                if let Some(a) = livre {
                    usados.push(a);
                }
                livre
            };
            if let Some(a) = p.acao_id {
                let dono: Option<i64> = db
                    .value("select projeto_id from acao where id = :a", &[("a", &a)])
                    .map_err(erro)?;
                if dono != Some(projeto) {
                    return Err(format!(
                        "O passo {} aponta para uma ação que não é deste projeto.",
                        ordem + 1
                    ));
                }
            }
            db.execute(
                "insert into passo (id, fluxo_id, ordem, nome, acao_id) values (:id, :f, :o, :n, :a)",
                &[
                    ("id", &id),
                    ("f", &fluxo.id),
                    ("o", &(ordem as i64)),
                    ("n", &p.nome.trim()),
                    ("a", &p.acao_id),
                ],
            )
            .map_err(erro)?;
        }
        Ok(())
    })
}

// Apaga um fluxo
pub fn apagar_fluxo(db: &Db, projeto: i64, id: i64) -> Result<(), String> {
    db.execute(
        "delete from fluxo where id = :id and projeto_id = :p",
        &[("id", &id), ("p", &projeto)],
    )
    .map_err(erro)?;
    Ok(())
}
// #endregion

// #region Ações
// As ações do projeto, com as operações na ordem
pub fn listar_acoes(db: &Db, projeto: i64) -> Result<Vec<Acao>, String> {
    let linhas = db.query("select id, nome, descricao from acao where projeto_id = :p order by nome collate nocase", &[("p", &projeto)]).map_err(erro)?;
    let ops = db
        .query(
            "select o.id, o.acao_id, o.tabela, o.campo, o.operacao from operacao o join acao a on a.id = o.acao_id
             where a.projeto_id = :p order by o.acao_id, o.ordem, o.id",
            &[("p", &projeto)],
        )
        .map_err(erro)?;
    let mut acoes = Vec::new();
    for l in &linhas {
        let id: i64 = l.get("id").map_err(erro)?;
        let mut a = Acao {
            id,
            nome: l.get("nome").map_err(erro)?,
            descricao: l.get("descricao").map_err(erro)?,
            operacoes: Vec::new(),
        };
        for o in ops
            .iter()
            .filter(|o| o.get::<i64>("acao_id").ok() == Some(id))
        {
            let texto: String = o.get("operacao").map_err(erro)?;
            let Some(operacao) = Operacao::de_texto(&texto) else {
                continue;
            };
            a.operacoes.push(OperacaoAcao {
                id: o.get("id").map_err(erro)?,
                tabela: o.get("tabela").map_err(erro)?,
                campo: o.get("campo").map_err(erro)?,
                operacao,
            });
        }
        acoes.push(a);
    }
    Ok(acoes)
}

// Cria uma ação vazia
pub fn criar_acao(db: &Db, projeto: i64, nome: &str, descricao: &str) -> Result<i64, String> {
    if nome.trim().is_empty() {
        return Err("Dê um nome à ação.".into());
    }
    nome_livre(db, "acao", "a ação", projeto, nome, 0)?;
    db.value(
        "insert into acao (projeto_id, nome, descricao) values (:p, :n, :d) returning id",
        &[
            ("p", &projeto),
            ("n", &nome.trim()),
            ("d", &descricao.trim()),
        ],
    )
    .map_err(erro)
}

// Troca nome, descrição e operações (a tabela e o campo precisam existir no projeto)
pub fn salvar_acao(db: &Db, projeto: i64, acao: &Acao) -> Result<(), String> {
    if acao.nome.trim().is_empty() {
        return Err("Dê um nome à ação.".into());
    }
    db.transaction(|db| -> Result<(), String> {
        nome_livre(db, "acao", "a ação", projeto, &acao.nome, acao.id)?;
        for (i, o) in acao.operacoes.iter().enumerate() {
            if acao.operacoes[..i].iter().any(|x| x.tabela == o.tabela && x.campo == o.campo && x.operacao == o.operacao) {
                let alvo = if o.campo.is_empty() { o.tabela.clone() } else { format!("{}.{}", o.tabela, o.campo) };
                return Err(format!("A operação {} {alvo} aparece duas vezes.", o.operacao.sigla()));
            }
        }
        let n = db
            .execute("update acao set nome = :n, descricao = :d where id = :id and projeto_id = :p", &[("n", &acao.nome.trim()), ("d", &acao.descricao.trim()), ("id", &acao.id), ("p", &projeto)])
            .map_err(erro)?;
        if n == 0 {
            return Err("A ação não existe mais.".into());
        }
        db.execute("delete from operacao where acao_id = :a", &[("a", &acao.id)]).map_err(erro)?;
        for (ordem, o) in acao.operacoes.iter().enumerate() {
            let tabela: Option<i64> = db.value("select id from tabela where projeto_id = :p and nome = :n", &[("p", &projeto), ("n", &o.tabela)]).map_err(erro)?;
            let Some(tabela) = tabela else {
                return Err(format!("A tabela \"{}\" não existe no projeto.", o.tabela));
            };
            if !o.campo.is_empty() {
                let existe: Option<i64> = db.value("select id from campo where tabela_id = :t and nome = :c", &[("t", &tabela), ("c", &o.campo)]).map_err(erro)?;
                if existe.is_none() {
                    return Err(format!("O campo \"{}.{}\" não existe.", o.tabela, o.campo));
                }
            }
            db.execute(
                "insert into operacao (acao_id, ordem, tabela, campo, operacao) values (:a, :o, :t, :c, :op)",
                &[("a", &acao.id), ("o", &(ordem as i64)), ("t", &o.tabela), ("c", &o.campo), ("op", &o.operacao.sigla())],
            )
            .map_err(erro)?;
        }
        Ok(())
    })
}

// Apaga uma ação (os passos que a usavam ficam sem ação)
pub fn apagar_acao(db: &Db, projeto: i64, id: i64) -> Result<(), String> {
    db.execute(
        "delete from acao where id = :id and projeto_id = :p",
        &[("id", &id), ("p", &projeto)],
    )
    .map_err(erro)?;
    Ok(())
}
// #endregion
