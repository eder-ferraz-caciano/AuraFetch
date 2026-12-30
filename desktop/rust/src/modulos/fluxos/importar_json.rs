//! Importa um projeto descrito em JSON (`aurafetch_fluxos: 1`): áreas, tabelas, ações com as
//! operações por campo e fluxos com os passos. Pensado para juntar com o schema real: a tabela
//! que já existe no projeto (vinda do catálogo) ganha a área e as descrições do JSON; a que não
//! existe só entra se trouxer campos. Tudo é conferido antes e gravado numa transação: com
//! qualquer problema, nada muda.

use aylis::db::Db;
use serde::Deserialize;

use crate::modulos::fluxos::dados::{areas, fluxos, projetos, tabelas};
use crate::modulos::fluxos::modelo::{
    Acao, Campo, Fluxo, Indice, Operacao, OperacaoAcao, Passo, ProjetoCompleto, Tabela,
};
use crate::modulos::fluxos::texto::erro_json;

// #region Formato
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Documento {
    pub aurafetch_fluxos: u32,
    pub projeto: ProjetoJson,
    #[serde(default)]
    pub areas: Vec<AreaJson>,
    #[serde(default)]
    pub tabelas: Vec<TabelaJson>,
    #[serde(default)]
    pub acoes: Vec<AcaoJson>,
    #[serde(default)]
    pub fluxos: Vec<FluxoJson>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjetoJson {
    pub nome: String,
    #[serde(default)]
    pub descricao: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AreaJson {
    pub area: String,
    #[serde(default)]
    pub cor: String,
    #[serde(default)]
    pub pai: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CampoJson {
    pub nome: String,
    #[serde(default)]
    pub tipo: String,
    #[serde(default)]
    pub pk: bool,
    #[serde(default = "sim")]
    pub nulo: bool,
    #[serde(default)]
    pub padrao: String,
    #[serde(default)]
    pub descricao: String,
    #[serde(default)]
    pub fk_tabela: String,
    #[serde(default)]
    pub fk_campo: String,
}

fn sim() -> bool {
    true
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TabelaJson {
    pub nome: String,
    #[serde(default)]
    pub area: String,
    #[serde(default)]
    pub descricao: String,
    #[serde(default)]
    pub campos: Vec<CampoJson>,
    #[serde(default)]
    pub indices: Vec<Indice>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OperacaoJson {
    pub tabela: String,
    #[serde(default)]
    pub campo: String,
    pub operacao: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AcaoJson {
    pub nome: String,
    #[serde(default)]
    pub descricao: String,
    #[serde(default)]
    pub operacoes: Vec<OperacaoJson>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PassoJson {
    #[serde(default)]
    pub nome: String,
    #[serde(default)]
    pub acao: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FluxoJson {
    pub nome: String,
    #[serde(default)]
    pub descricao: String,
    #[serde(default)]
    pub passos: Vec<PassoJson>,
}

/// O que a importação fez.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Resumo {
    pub projeto: i64,
    pub areas: usize,
    pub tabelas_novas: usize,
    pub tabelas_completadas: usize,
    pub acoes: usize,
    pub acoes_novas: usize,
    pub fluxos: usize,
    pub fluxos_novos: usize,
}

impl Resumo {
    // A frase para a tela
    pub fn texto(&self) -> String {
        format!(
            "{} área(s) nova(s); tabelas: {} nova(s), {} completada(s); ações: {} nova(s), {} atualizada(s); fluxos: {} novo(s), {} atualizado(s).",
            self.areas,
            self.tabelas_novas,
            self.tabelas_completadas,
            self.acoes_novas,
            self.acoes - self.acoes_novas,
            self.fluxos_novos,
            self.fluxos - self.fluxos_novos
        )
    }
}
// #endregion

// #region Ler
// Lê e confere a versão do formato
pub fn ler(texto: &str) -> Result<Documento, String> {
    let d: Documento = serde_json::from_str(texto).map_err(|e| erro_json(&e))?;
    if d.aurafetch_fluxos != 1 {
        return Err(format!(
            "Formato {} desconhecido (esperado aurafetch_fluxos: 1).",
            d.aurafetch_fluxos
        ));
    }
    Ok(d)
}
// #endregion

// #region Conferir
// Confere tudo contra o projeto como ficará (tabelas atuais + novas do JSON)
fn conferir(d: &Documento, atual: &ProjetoCompleto) -> Result<(), String> {
    let mut p: Vec<String> = Vec::new();
    let tem_area = |n: &str| {
        n.is_empty()
            || atual.area(n).is_some()
            || d.areas.iter().any(|a| a.area.eq_ignore_ascii_case(n))
    };
    for (i, a) in d.areas.iter().enumerate() {
        if let Err(e) = areas::validar_nome(&a.area) {
            p.push(format!("área {}: {e}", i + 1));
        }
        if let Err(e) = areas::validar_cor(&a.cor) {
            p.push(format!("área {}: {e}", a.area));
        }
        if d.areas[..i]
            .iter()
            .any(|b| b.area.eq_ignore_ascii_case(&a.area))
        {
            p.push(format!("área {} repetida", a.area));
        }
        if a.pai.eq_ignore_ascii_case(&a.area) {
            p.push(format!("área {} dentro de si mesma", a.area));
        } else if !tem_area(&a.pai) {
            p.push(format!("área {}: a mãe {} não existe", a.area, a.pai));
        }
    }
    // Campos de cada tabela no fim: do projeto ou do JSON
    let campos_de = |t: &str| -> Option<Vec<String>> {
        if let Some(x) = atual.tabela(t) {
            return Some(x.campos.iter().map(|c| c.nome.clone()).collect());
        }
        d.tabelas
            .iter()
            .find(|x| x.nome == t && !x.campos.is_empty())
            .map(|x| x.campos.iter().map(|c| c.nome.clone()).collect())
    };
    for (i, t) in d.tabelas.iter().enumerate() {
        if d.tabelas[..i].iter().any(|b| b.nome == t.nome) {
            p.push(format!("tabela {} repetida", t.nome));
        }
        if !tem_area(&t.area) {
            p.push(format!("tabela {}: a área {} não existe", t.nome, t.area));
        }
        match atual.tabela(&t.nome) {
            Some(x) => {
                for c in &t.campos {
                    if x.campo(&c.nome).is_none() {
                        p.push(format!(
                            "tabela {}: o campo {} não existe no schema",
                            t.nome, c.nome
                        ));
                    }
                }
            }
            None if t.campos.is_empty() => p.push(format!(
                "tabela {} não existe no projeto e veio sem campos",
                t.nome
            )),
            None => {
                if let Err(e) = tabelas::validar_nome(&t.nome, "a tabela") {
                    p.push(e);
                }
                for c in &t.campos {
                    if let Err(e) = tabelas::validar_tipo(&c.nome, &c.tipo) {
                        p.push(format!("tabela {}: {e}", t.nome));
                    }
                    if !c.fk_tabela.is_empty() && campos_de(&c.fk_tabela).is_none() {
                        p.push(format!(
                            "{}.{}: a FK aponta para {}, que não existe",
                            t.nome, c.nome, c.fk_tabela
                        ));
                    }
                }
            }
        }
    }
    for (i, a) in d.acoes.iter().enumerate() {
        if a.nome.trim().is_empty() {
            p.push(format!("ação {} sem nome", i + 1));
        }
        if d.acoes[..i]
            .iter()
            .any(|b| b.nome.trim().eq_ignore_ascii_case(a.nome.trim()))
        {
            p.push(format!("ação {} repetida", a.nome));
        }
        for o in &a.operacoes {
            if Operacao::de_texto(&o.operacao).is_none() {
                p.push(format!(
                    "ação {}: operação {} (use INSERT, UPDATE, SELECT ou DELETE)",
                    a.nome, o.operacao
                ));
            }
            match campos_de(&o.tabela) {
                None => p.push(format!("ação {}: a tabela {} não existe", a.nome, o.tabela)),
                Some(c) if !o.campo.is_empty() && !c.contains(&o.campo) => p.push(format!(
                    "ação {}: o campo {}.{} não existe",
                    a.nome, o.tabela, o.campo
                )),
                _ => {}
            }
        }
    }
    for (i, f) in d.fluxos.iter().enumerate() {
        if f.nome.trim().is_empty() {
            p.push(format!("fluxo {} sem nome", i + 1));
        }
        if d.fluxos[..i]
            .iter()
            .any(|b| b.nome.trim().eq_ignore_ascii_case(f.nome.trim()))
        {
            p.push(format!("fluxo {} repetido", f.nome));
        }
        if f.passos.is_empty() {
            p.push(format!("fluxo {} sem passos", f.nome));
        }
        for (j, s) in f.passos.iter().enumerate() {
            if s.acao.is_empty() && s.nome.trim().is_empty() {
                p.push(format!("fluxo {}: passo {} vazio", f.nome, j + 1));
            }
            let existe = s.acao.is_empty()
                || d.acoes
                    .iter()
                    .any(|a| a.nome.trim().eq_ignore_ascii_case(s.acao.trim()))
                || atual
                    .acoes
                    .iter()
                    .any(|a| a.nome.eq_ignore_ascii_case(s.acao.trim()));
            if !existe {
                p.push(format!(
                    "fluxo {}: passo {} aponta para a ação {}, que não existe",
                    f.nome,
                    j + 1,
                    s.acao
                ));
            }
        }
    }
    if p.is_empty() {
        return Ok(());
    }
    let total = p.len();
    p.truncate(20);
    let mais = if total > 20 {
        format!("\n… e mais {}.", total - 20)
    } else {
        String::new()
    };
    Err(format!(
        "O JSON tem {total} problema(s); nada foi importado:\n- {}{mais}",
        p.join("\n- ")
    ))
}
// #endregion

// #region Gravar
// Importa no projeto com o nome do JSON (cria se não houver)
pub fn importar(db: &Db, d: &Documento) -> Result<Resumo, String> {
    let nome = d.projeto.nome.trim();
    if nome.is_empty() {
        return Err("O projeto do JSON está sem nome.".into());
    }
    match projetos::por_nome(db, nome)? {
        Some(p) => importar_em(db, p.id, d),
        None => {
            // Projeto novo: confere antes de criar (com problema, nem o projeto fica)
            let vazio = ProjetoCompleto::default();
            if !d.tabelas.is_empty() && d.tabelas.iter().all(|t| t.campos.is_empty()) {
                return Err(format!(
                    "O projeto \"{nome}\" ainda não existe e o JSON só descreve as tabelas (sem campos). \
                     Importe antes o schema: crie o projeto \"{nome}\" e use \"Importar tabelas\" com o banco real; \
                     depois importe este JSON. Nada foi criado."
                ));
            }
            conferir(d, &vazio)?;
            let id = projetos::criar(db, nome, &d.projeto.descricao)?;
            importar_em(db, id, d).inspect_err(|_| {
                let _ = projetos::apagar(db, id);
            })
        }
    }
}

// Importa num projeto que já existe
pub fn importar_em(db: &Db, projeto: i64, d: &Documento) -> Result<Resumo, String> {
    let atual = projetos::carregar(db, projeto)?;
    conferir(d, &atual)?;
    db.transaction(|db| -> Result<Resumo, String> {
        let mut r = Resumo {
            projeto,
            ..Resumo::default()
        };
        // Áreas: as mães primeiro (várias passadas)
        let mut faltam: Vec<&AreaJson> = d
            .areas
            .iter()
            .filter(|a| {
                projetos::carregar(db, projeto)
                    .map(|p| p.area(&a.area).is_none())
                    .unwrap_or(true)
            })
            .collect();
        while !faltam.is_empty() {
            let agora = projetos::carregar(db, projeto)?;
            let (prontas, resto): (Vec<&AreaJson>, Vec<&AreaJson>) = faltam
                .into_iter()
                .partition(|a| a.pai.is_empty() || agora.area(&a.pai).is_some());
            if prontas.is_empty() {
                return Err("As áreas do JSON formam um ciclo de mães.".into());
            }
            for a in prontas {
                areas::criar(db, projeto, a.area.trim(), &a.cor, &a.pai)?;
                r.areas += 1;
            }
            faltam = resto;
        }
        // Tabelas
        for t in &d.tabelas {
            let area = projetos::carregar(db, projeto)?
                .area(&t.area)
                .map(|a| a.nome.clone())
                .unwrap_or_default();
            match atual.tabela(&t.nome) {
                Some(x) => {
                    let mut nova = x.clone();
                    if !t.descricao.is_empty() {
                        nova.descricao = t.descricao.clone();
                    }
                    for c in &t.campos {
                        if let Some(alvo) = nova.campos.iter_mut().find(|k| k.nome == c.nome) {
                            if !c.descricao.is_empty() {
                                alvo.descricao = c.descricao.clone();
                            }
                        }
                    }
                    tabelas::salvar(db, projeto, x.id, &nova)?;
                    r.tabelas_completadas += 1;
                }
                None => {
                    let nova = Tabela {
                        id: 0,
                        schema: String::new(),
                        nome: t.nome.clone(),
                        descricao: t.descricao.clone(),
                        campos: t
                            .campos
                            .iter()
                            .map(|c| Campo {
                                id: 0,
                                nome: c.nome.clone(),
                                tipo: c.tipo.clone(),
                                pk: c.pk,
                                nulo: c.nulo && !c.pk,
                                padrao: c.padrao.clone(),
                                descricao: c.descricao.clone(),
                                fk_tabela: c.fk_tabela.clone(),
                                fk_campo: c.fk_campo.clone(),
                            })
                            .collect(),
                        indices: t.indices.clone(),
                        area: String::new(),
                    };
                    tabelas::criar(db, projeto, &nova)?;
                    r.tabelas_novas += 1;
                }
            }
            areas::mover_tabelas(db, projeto, std::slice::from_ref(&t.nome), &area)?;
        }
        // Ações: a de mesmo nome é trocada
        let existentes = fluxos::listar_acoes(db, projeto)?;
        for a in &d.acoes {
            let id = match existentes
                .iter()
                .find(|x| x.nome.eq_ignore_ascii_case(a.nome.trim()))
            {
                Some(x) => x.id,
                None => {
                    r.acoes_novas += 1;
                    fluxos::criar_acao(db, projeto, a.nome.trim(), &a.descricao)?
                }
            };
            let mut ops: Vec<OperacaoAcao> = Vec::new();
            for o in &a.operacoes {
                let op = Operacao::de_texto(&o.operacao).ok_or("operação inválida")?;
                if !ops
                    .iter()
                    .any(|x| x.tabela == o.tabela && x.campo == o.campo && x.operacao == op)
                {
                    ops.push(OperacaoAcao {
                        id: 0,
                        tabela: o.tabela.clone(),
                        campo: o.campo.clone(),
                        operacao: op,
                    });
                }
            }
            fluxos::salvar_acao(
                db,
                projeto,
                &Acao {
                    id,
                    nome: a.nome.trim().to_string(),
                    descricao: a.descricao.clone(),
                    operacoes: ops,
                },
            )?;
            r.acoes += 1;
        }
        // Fluxos: o de mesmo nome é trocado
        let acoes = fluxos::listar_acoes(db, projeto)?;
        let existentes = fluxos::listar_fluxos(db, projeto)?;
        for f in &d.fluxos {
            let id = match existentes
                .iter()
                .find(|x| x.nome.eq_ignore_ascii_case(f.nome.trim()))
            {
                Some(x) => x.id,
                None => {
                    r.fluxos_novos += 1;
                    fluxos::criar_fluxo(db, projeto, f.nome.trim(), &f.descricao)?
                }
            };
            let passos = f
                .passos
                .iter()
                .enumerate()
                .map(|(i, s)| {
                    let acao = acoes
                        .iter()
                        .find(|a| a.nome.eq_ignore_ascii_case(s.acao.trim()));
                    Passo {
                        id: 0,
                        ordem: i as i64 + 1,
                        nome: if s.nome.trim().is_empty() {
                            acao.map(|a| a.nome.clone()).unwrap_or_default()
                        } else {
                            s.nome.trim().to_string()
                        },
                        acao_id: acao.map(|a| a.id),
                    }
                })
                .collect();
            fluxos::salvar_fluxo(
                db,
                projeto,
                &Fluxo {
                    id,
                    nome: f.nome.trim().to_string(),
                    descricao: f.descricao.clone(),
                    passos,
                },
            )?;
            r.fluxos += 1;
        }
        Ok(r)
    })
}
// #endregion
