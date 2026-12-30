//! As propostas de mudança: o MCP cria e edita rascunhos e envia; só a tela aceita (aplica no
//! schema, numa transação) ou recusa. Cada decisão vai para a auditoria.

use aylis::db::Db;

use super::{auditoria, erro, tabelas};
use crate::modulos::fluxos::modelo::{EstadoProposta, Mudanca, ProjetoCompleto, Proposta, Tabela};

/// Quantas mudanças cabem numa proposta.
pub const MAX_MUDANCAS: usize = 200;

// #region Consultas
// As propostas do projeto (as pendentes primeiro, depois as mais novas)
pub fn listar(db: &Db, projeto: i64) -> Result<Vec<Proposta>, String> {
    let linhas = db
        .query(
            "select id, projeto_id, titulo, justificativa, origem, estado, mudancas, coalesce(datetime(criada_em, 'localtime'), criada_em) as criada_em from proposta where projeto_id = :p
             order by case estado when 'pendente' then 0 when 'rascunho' then 1 else 2 end, id desc",
            &[("p", &projeto)],
        )
        .map_err(erro)?;
    linhas
        .iter()
        .map(|l| {
            let mudancas: String = l.get("mudancas").map_err(erro)?;
            let estado: String = l.get("estado").map_err(erro)?;
            Ok(Proposta {
                id: l.get("id").map_err(erro)?,
                projeto_id: l.get("projeto_id").map_err(erro)?,
                titulo: l.get("titulo").map_err(erro)?,
                justificativa: l.get("justificativa").map_err(erro)?,
                origem: l.get("origem").map_err(erro)?,
                estado: EstadoProposta::de_texto(&estado),
                mudancas: serde_json::from_str(&mudancas).unwrap_or_default(),
                criada_em: l.get("criada_em").map_err(erro)?,
            })
        })
        .collect()
}

// Uma proposta pelo id
pub fn ler(db: &Db, id: i64) -> Result<Proposta, String> {
    let projeto: Option<i64> = db
        .value(
            "select projeto_id from proposta where id = :id",
            &[("id", &id)],
        )
        .map_err(erro)?;
    let projeto = projeto.ok_or_else(|| format!("A proposta {id} não existe."))?;
    listar(db, projeto)?
        .into_iter()
        .find(|p| p.id == id)
        .ok_or_else(|| format!("A proposta {id} não existe."))
}
// #endregion

// #region Rascunhos
// Cria um rascunho (as mudanças são conferidas contra o projeto)
pub fn criar(
    db: &Db,
    projeto: &ProjetoCompleto,
    titulo: &str,
    justificativa: &str,
    origem: &str,
    mudancas: &[Mudanca],
) -> Result<i64, String> {
    conferir(projeto, mudancas)?;
    if titulo.trim().is_empty() {
        return Err("Dê um título à proposta.".into());
    }
    let json = serde_json::to_string(mudancas).map_err(|e| e.to_string())?;
    db.value(
        "insert into proposta (projeto_id, titulo, justificativa, origem, mudancas) values (:p, :t, :j, :o, :m) returning id",
        &[("p", &projeto.projeto.id), ("t", &titulo.trim()), ("j", &justificativa.trim()), ("o", &origem), ("m", &json)],
    )
    .map_err(erro)
}

// Troca as mudanças de um rascunho (só rascunho é editável)
pub fn editar(
    db: &Db,
    projeto: &ProjetoCompleto,
    id: i64,
    titulo: Option<&str>,
    justificativa: Option<&str>,
    mudancas: Option<&[Mudanca]>,
) -> Result<(), String> {
    let atual = ler(db, id)?;
    if atual.projeto_id != projeto.projeto.id {
        return Err("A proposta é de outro projeto.".into());
    }
    if atual.estado != EstadoProposta::Rascunho {
        return Err(format!(
            "A proposta {id} já foi enviada ({}): só rascunho é editável.",
            atual.estado.texto()
        ));
    }
    let mudancas = mudancas.map(<[Mudanca]>::to_vec).unwrap_or(atual.mudancas);
    conferir(projeto, &mudancas)?;
    let titulo = titulo.map(str::trim).unwrap_or(&atual.titulo).to_string();
    if titulo.is_empty() {
        return Err("Dê um título à proposta.".into());
    }
    let justificativa = justificativa
        .map(str::trim)
        .unwrap_or(&atual.justificativa)
        .to_string();
    let json = serde_json::to_string(&mudancas).map_err(|e| e.to_string())?;
    db.execute(
        "update proposta set titulo = :t, justificativa = :j, mudancas = :m where id = :id",
        &[
            ("t", &titulo),
            ("j", &justificativa),
            ("m", &json),
            ("id", &id),
        ],
    )
    .map_err(erro)?;
    Ok(())
}

// Envia o rascunho para a decisão do Eder
pub fn enviar(db: &Db, id: i64) -> Result<(), String> {
    let n = db
        .execute(
            "update proposta set estado = 'pendente' where id = :id and estado = 'rascunho'",
            &[("id", &id)],
        )
        .map_err(erro)?;
    if n == 0 {
        return Err(format!("A proposta {id} não é um rascunho."));
    }
    Ok(())
}
// #endregion

// #region Decisão (só a tela)
// Aplica a proposta pendente no schema e marca como aceita (tudo ou nada)
pub fn aceitar(db: &Db, id: i64) -> Result<(), String> {
    let p = ler(db, id)?;
    if p.estado != EstadoProposta::Pendente {
        return Err(format!(
            "A proposta {id} não está pendente ({}).",
            p.estado.texto()
        ));
    }
    let projeto = super::projetos::carregar(db, p.projeto_id)?;
    conferir(&projeto, &p.mudancas)?;
    let depois = aplicar(&projeto, &p.mudancas)?;
    db.transaction(|db| -> Result<(), String> {
        // Campos renomeados: as operações e as FKs que apontavam para o nome antigo acompanham
        for m in &p.mudancas {
            if let Mudanca::AlterarCampo { tabela, campo, novo } = m
                && &novo.nome != campo
            {
                let pr = projeto.projeto.id;
                db.execute(
                    "update operacao set campo = :novo where tabela = :t and campo = :antigo and acao_id in (select id from acao where projeto_id = :p)",
                    &[("novo", &novo.nome), ("t", tabela), ("antigo", campo), ("p", &pr)],
                )
                .map_err(erro)?;
                db.execute(
                    "update campo set fk_campo = :novo where fk_tabela = :t and fk_campo = :antigo and tabela_id in (select id from tabela where projeto_id = :p)",
                    &[("novo", &novo.nome), ("t", tabela), ("antigo", campo), ("p", &pr)],
                )
                .map_err(erro)?;
            }
        }
        // Áreas novas (na ordem: a mãe vem antes da filha)
        for a in &depois.areas {
            if projeto.area(&a.nome).is_none() {
                super::areas::criar(db, projeto.projeto.id, &a.nome, &a.cor, &a.pai)?;
            }
        }
        // Tabelas que saíram, que entraram e que mudaram
        for t in &projeto.tabelas {
            if depois.tabela(&t.nome).is_none() {
                tabelas::apagar(db, projeto.projeto.id, &t.nome)?;
            }
        }
        for t in &depois.tabelas {
            match projeto.tabela(&t.nome) {
                None => {
                    tabelas::criar(db, projeto.projeto.id, t)?;
                }
                Some(antes) if antes != t => {
                    tabelas::salvar(db, projeto.projeto.id, antes.id, t)?;
                    if antes.area != t.area {
                        super::areas::mover_tabelas(db, projeto.projeto.id, std::slice::from_ref(&t.nome), &t.area)?;
                    }
                }
                _ => {}
            }
        }
        db.execute("update proposta set estado = 'aceita', decidida_em = datetime('now') where id = :id", &[("id", &id)]).map_err(erro)?;
        auditoria::registrar(db, "ui", "aceitar_proposta", &format!("{{\"id\":{id}}}"), &format!("{} mudanças aplicadas", p.mudancas.len()))
    })
}

// Recusa a proposta pendente (nada muda no schema)
pub fn recusar(db: &Db, id: i64) -> Result<(), String> {
    let n = db.execute("update proposta set estado = 'recusada', decidida_em = datetime('now') where id = :id and estado = 'pendente'", &[("id", &id)]).map_err(erro)?;
    if n == 0 {
        return Err(format!("A proposta {id} não está pendente."));
    }
    auditoria::registrar(
        db,
        "ui",
        "recusar_proposta",
        &format!("{{\"id\":{id}}}"),
        "recusada",
    )
}
// #endregion

// #region Aplicar em memória
// Confere que as mudanças fazem sentido no projeto (sem gravar nada)
pub fn conferir(projeto: &ProjetoCompleto, mudancas: &[Mudanca]) -> Result<(), String> {
    if mudancas.is_empty() {
        return Err("A proposta não tem nenhuma mudança.".into());
    }
    if mudancas.len() > MAX_MUDANCAS {
        return Err(format!(
            "Mudanças demais numa proposta ({}; o máximo é {MAX_MUDANCAS}).",
            mudancas.len()
        ));
    }
    aplicar(projeto, mudancas).map(|_| ())
}

// O projeto como fica depois das mudanças (a base do "como vai ficar")
pub fn aplicar(projeto: &ProjetoCompleto, mudancas: &[Mudanca]) -> Result<ProjetoCompleto, String> {
    let mut p = projeto.clone();
    // As FKs que a proposta declara: o alvo precisa existir no fim
    let mut fks: Vec<(usize, String, String, String)> = Vec::new();
    let validar_campo = |c: &Campo| -> Result<(), String> {
        tabelas::validar_nome(&c.nome, "campo")?;
        tabelas::validar_tipo(&c.nome, &c.tipo)
    };
    for (i, m) in mudancas.iter().enumerate() {
        let n = i + 1;
        let erro = |texto: String| format!("Mudança {n}: {texto}");
        match m {
            Mudanca::NovaTabela {
                tabela,
                descricao,
                campos,
                area,
            } => {
                let area = area.clone().unwrap_or_default();
                if !area.is_empty() && p.area(&area).is_none() {
                    return Err(erro(format!("a área {area} não existe.")));
                }
                tabelas::validar_nome(tabela, "tabela").map_err(erro)?;
                if p.tabelas
                    .iter()
                    .any(|t| t.nome.eq_ignore_ascii_case(tabela.trim()))
                {
                    return Err(erro(format!("a tabela {tabela} já existe.")));
                }
                if campos.is_empty() {
                    return Err(erro(format!(
                        "a tabela {tabela} precisa de pelo menos um campo."
                    )));
                }
                for (j, c) in campos.iter().enumerate() {
                    validar_campo(c).map_err(erro)?;
                    if campos[..j]
                        .iter()
                        .any(|x| x.nome.eq_ignore_ascii_case(&c.nome))
                    {
                        return Err(erro(format!(
                            "o campo {tabela}.{} aparece duas vezes.",
                            c.nome
                        )));
                    }
                    if c.e_fk() {
                        fks.push((n, tabela.trim().into(), c.nome.clone(), c.fk_tabela.clone()));
                    }
                }
                p.tabelas.push(Tabela {
                    id: 0,
                    schema: String::new(),
                    nome: tabela.trim().into(),
                    descricao: descricao.clone().unwrap_or_default(),
                    campos: campos.clone(),
                    indices: Vec::new(),
                    area,
                });
            }
            Mudanca::RemoverTabela { tabela } => {
                // Em uso (FK de outra tabela ou operação de uma ação): recusa, como no editor
                let mut usos: Vec<String> = p
                    .tabelas
                    .iter()
                    .filter(|t| &t.nome != tabela)
                    .flat_map(|t| {
                        t.campos
                            .iter()
                            .filter(|c| &c.fk_tabela == tabela)
                            .map(move |c| format!("FK {}.{}", t.nome, c.nome))
                    })
                    .collect();
                for a in &p.acoes {
                    if a.operacoes.iter().any(|o| &o.tabela == tabela) {
                        usos.push(format!("ação \"{}\"", a.nome));
                    }
                }
                if !usos.is_empty() {
                    let total = usos.len();
                    usos.truncate(8);
                    let mais = if total > 8 {
                        format!(" e mais {}", total - 8)
                    } else {
                        String::new()
                    };
                    return Err(erro(format!(
                        "a tabela {tabela} ainda é usada ({}{mais}); tire antes esses usos: as FKs com remover_campo ou alterar_campo nesta proposta, as operações das ações na aba Ações.",
                        usos.join(", ")
                    )));
                }
                let antes = p.tabelas.len();
                p.tabelas.retain(|t| &t.nome != tabela);
                if p.tabelas.len() == antes {
                    return Err(erro(format!("a tabela {tabela} não existe.")));
                }
            }
            Mudanca::NovoCampo { tabela, campo } => {
                validar_campo(campo).map_err(erro)?;
                if campo.e_fk() {
                    fks.push((
                        n,
                        tabela.clone(),
                        campo.nome.clone(),
                        campo.fk_tabela.clone(),
                    ));
                }
                let t = p
                    .tabelas
                    .iter_mut()
                    .find(|t| &t.nome == tabela)
                    .ok_or_else(|| erro(format!("a tabela {tabela} não existe.")))?;
                if t.campo(&campo.nome).is_some() {
                    return Err(erro(format!("o campo {tabela}.{} já existe.", campo.nome)));
                }
                t.campos.push(campo.clone());
            }
            Mudanca::RemoverCampo { tabela, campo } => {
                let t = p
                    .tabelas
                    .iter_mut()
                    .find(|t| &t.nome == tabela)
                    .ok_or_else(|| erro(format!("a tabela {tabela} não existe.")))?;
                let antes = t.campos.len();
                t.campos.retain(|c| &c.nome != campo);
                if t.campos.len() == antes {
                    return Err(erro(format!("o campo {tabela}.{campo} não existe.")));
                }
            }
            Mudanca::AlterarCampo {
                tabela,
                campo,
                novo,
            } => {
                validar_campo(novo).map_err(erro)?;
                if novo.e_fk() {
                    fks.push((n, tabela.clone(), novo.nome.clone(), novo.fk_tabela.clone()));
                }
                let t = p
                    .tabelas
                    .iter_mut()
                    .find(|t| &t.nome == tabela)
                    .ok_or_else(|| erro(format!("a tabela {tabela} não existe.")))?;
                if novo.nome != *campo && t.campo(&novo.nome).is_some() {
                    return Err(erro(format!("o campo {tabela}.{} já existe.", novo.nome)));
                }
                let c = t
                    .campos
                    .iter_mut()
                    .find(|c| &c.nome == campo)
                    .ok_or_else(|| erro(format!("o campo {tabela}.{campo} não existe.")))?;
                *c = Campo {
                    id: c.id,
                    ..novo.clone()
                };
                if novo.nome != *campo {
                    for o in &mut p.tabelas {
                        for x in o
                            .campos
                            .iter_mut()
                            .filter(|x| &x.fk_tabela == tabela && &x.fk_campo == campo)
                        {
                            x.fk_campo = novo.nome.clone();
                        }
                    }
                }
            }
            Mudanca::NovaArea { area, cor, pai } => {
                super::areas::validar_nome(area).map_err(erro)?;
                let cor = cor.clone().unwrap_or_default();
                super::areas::validar_cor(&cor).map_err(erro)?;
                if p.areas
                    .iter()
                    .any(|a| a.nome.eq_ignore_ascii_case(area.trim()))
                {
                    return Err(erro(format!("a área {area} já existe.")));
                }
                let pai = pai.clone().unwrap_or_default();
                if !pai.is_empty() && p.area(&pai).is_none() {
                    return Err(erro(format!("a área-mãe {pai} não existe.")));
                }
                p.areas.push(crate::modulos::fluxos::modelo::Area {
                    id: 0,
                    nome: area.trim().into(),
                    cor,
                    pai,
                    recolhida: false,
                });
            }
            Mudanca::MoverTabela { tabela, area } => {
                if !area.is_empty() && p.area(area).is_none() {
                    return Err(erro(format!("a área {area} não existe.")));
                }
                let t = p
                    .tabelas
                    .iter_mut()
                    .find(|t| &t.nome == tabela)
                    .ok_or_else(|| erro(format!("a tabela {tabela} não existe.")))?;
                if &t.area == area {
                    return Err(erro(format!("a tabela {tabela} já está nessa área.")));
                }
                t.area = area.clone();
            }
        }
    }
    let nomes: Vec<String> = p.tabelas.iter().map(|t| t.nome.clone()).collect();
    for (n, tabela, campo, alvo) in &fks {
        if !nomes.contains(alvo) && nomes.contains(tabela) {
            return Err(format!(
                "Mudança {n}: a FK {tabela}.{campo} aponta para a tabela {alvo}, que não existe."
            ));
        }
    }
    // FKs para tabelas que não existem mais deixam de ser FK (como no apagar)
    for t in &mut p.tabelas {
        for c in &mut t.campos {
            if c.e_fk() && !nomes.contains(&c.fk_tabela) {
                c.fk_tabela.clear();
                c.fk_campo.clear();
            }
        }
    }
    Ok(p)
}

use crate::modulos::fluxos::modelo::Campo;
// #endregion
