//! O projeto de exemplo (dados fictícios): "Manejo Animal (exemplo)", com tabelas, ações e
//! dois fluxos. Entra no banco só quando ele ainda não tem projeto nenhum.

use aylis::db::Db;

use crate::modulos::fluxos::dados::{areas, fluxos, projetos, tabelas};
use crate::modulos::fluxos::modelo::{
    Acao, Area, Campo, Fluxo, Indice, Operacao, OperacaoAcao, Passo, Projeto, ProjetoCompleto,
    Tabela,
};

/// O nome do projeto de exemplo.
pub const NOME: &str = "Manejo Animal (exemplo)";

// #region Montagem
// Um campo: nome, tipo, pk, nulo e a FK ("tabela" ou "")
fn c(nome: &str, tipo: &str, pk: bool, nulo: bool, fk: &str, descricao: &str) -> Campo {
    Campo {
        id: 0,
        nome: nome.into(),
        tipo: tipo.into(),
        pk,
        nulo,
        padrao: String::new(),
        descricao: descricao.into(),
        fk_tabela: fk.into(),
        fk_campo: if fk.is_empty() {
            String::new()
        } else {
            "id".into()
        },
    }
}

// Uma operação da ação
fn op(tabela: &str, campo: &str, o: Operacao) -> OperacaoAcao {
    OperacaoAcao {
        id: 0,
        tabela: tabela.into(),
        campo: campo.into(),
        operacao: o,
    }
}

// O projeto de exemplo em memória (os ids são locais: 1, 2, 3...)
pub fn exemplo() -> ProjetoCompleto {
    use Operacao::*;
    let t =
        |id: i64, nome: &str, descricao: &str, campos: Vec<Campo>, indices: Vec<Indice>| Tabela {
            id,
            schema: String::new(),
            nome: nome.into(),
            descricao: descricao.into(),
            campos,
            indices,
            area: area_de(nome).into(),
        };
    let tabelas = vec![
        t(
            1,
            "propriedade",
            "Fazendas e sítios",
            vec![
                c("id", "serial", true, false, "", ""),
                c("nome", "varchar(120)", false, false, "", "Nome da fazenda"),
                c("municipio", "varchar(80)", false, true, "", ""),
                c(
                    "area_ha",
                    "numeric(10,2)",
                    false,
                    true,
                    "",
                    "Área em hectares",
                ),
            ],
            vec![],
        ),
        t(
            2,
            "lote",
            "Grupos de manejo dentro da propriedade",
            vec![
                c("id", "serial", true, false, "", ""),
                c("propriedade_id", "integer", false, false, "propriedade", ""),
                c("nome", "varchar(60)", false, false, "", ""),
                c("capacidade", "integer", false, true, "", ""),
            ],
            vec![Indice {
                nome: "ix_lote_propriedade".into(),
                unico: false,
                campos: vec!["propriedade_id".into()],
            }],
        ),
        t(
            3,
            "raca",
            "Raças cadastradas",
            vec![
                c("id", "serial", true, false, "", ""),
                c("nome", "varchar(60)", false, false, "", ""),
                c(
                    "especie",
                    "varchar(30)",
                    false,
                    false,
                    "",
                    "bovino, ovino...",
                ),
            ],
            vec![],
        ),
        t(
            4,
            "animal",
            "Cada animal do rebanho",
            vec![
                c("id", "serial", true, false, "", ""),
                c(
                    "brinco",
                    "varchar(20)",
                    false,
                    false,
                    "",
                    "Identificação no brinco",
                ),
                c("raca_id", "integer", false, false, "raca", ""),
                c("lote_id", "integer", false, true, "lote", "Lote atual"),
                c(
                    "mae_id",
                    "integer",
                    false,
                    true,
                    "animal",
                    "Mãe (se nascida na fazenda)",
                ),
                c("sexo", "char(1)", false, false, "", "M ou F"),
                c("nascimento", "date", false, true, "", ""),
                c(
                    "situacao",
                    "varchar(12)",
                    false,
                    false,
                    "",
                    "ativo, vendido, morto",
                ),
            ],
            vec![Indice {
                nome: "ux_animal_brinco".into(),
                unico: true,
                campos: vec!["brinco".into()],
            }],
        ),
        t(
            5,
            "pesagem",
            "Pesagens periódicas",
            vec![
                c("id", "serial", true, false, "", ""),
                c("animal_id", "integer", false, false, "animal", ""),
                c("data", "date", false, false, "", ""),
                c("peso_kg", "numeric(7,2)", false, false, "", ""),
                c(
                    "usuario_id",
                    "integer",
                    false,
                    false,
                    "usuario",
                    "Quem pesou",
                ),
            ],
            vec![],
        ),
        t(
            6,
            "vacina",
            "Catálogo de vacinas",
            vec![
                c("id", "serial", true, false, "", ""),
                c("nome", "varchar(80)", false, false, "", ""),
                c("carencia_dias", "integer", false, true, "", ""),
            ],
            vec![],
        ),
        t(
            7,
            "aplicacao_vacina",
            "Vacinas aplicadas",
            vec![
                c("id", "serial", true, false, "", ""),
                c("animal_id", "integer", false, false, "animal", ""),
                c("vacina_id", "integer", false, false, "vacina", ""),
                c("data", "date", false, false, "", ""),
                c("dose_ml", "numeric(5,2)", false, true, "", ""),
                c("usuario_id", "integer", false, false, "usuario", ""),
            ],
            vec![],
        ),
        t(
            8,
            "movimentacao",
            "Entradas, saídas e trocas de lote",
            vec![
                c("id", "serial", true, false, "", ""),
                c("animal_id", "integer", false, false, "animal", ""),
                c("lote_origem_id", "integer", false, true, "lote", ""),
                c("lote_destino_id", "integer", false, true, "lote", ""),
                c(
                    "tipo",
                    "varchar(12)",
                    false,
                    false,
                    "",
                    "entrada, saida, troca",
                ),
                c("data", "timestamp", false, false, "", ""),
            ],
            vec![],
        ),
        t(
            9,
            "usuario",
            "Quem opera o sistema",
            vec![
                c("id", "serial", true, false, "", ""),
                c("nome", "varchar(120)", false, false, "", ""),
                c("email", "varchar(160)", false, false, "", ""),
            ],
            vec![],
        ),
        t(
            10,
            "auditoria_evento",
            "Quem mexeu em quê (trilha de auditoria)",
            vec![
                c("id", "bigserial", true, false, "", ""),
                c("usuario_id", "integer", false, false, "usuario", "Quem fez"),
                c(
                    "tabela",
                    "varchar(60)",
                    false,
                    false,
                    "",
                    "A tabela alterada",
                ),
                c("operacao", "char(1)", false, false, "", "I, U ou D"),
                c("quando", "timestamp", false, false, "", ""),
                c("dados", "jsonb", false, true, "", "O registro antes/depois"),
            ],
            vec![],
        ),
    ];
    let acoes = vec![
        Acao {
            id: 1,
            nome: "Cadastrar novo animal".into(),
            descricao: "Entrada de um animal no rebanho".into(),
            operacoes: vec![
                op("raca", "id", Select),
                op("lote", "id", Select),
                op("animal", "brinco", Insert),
                op("animal", "raca_id", Insert),
                op("animal", "lote_id", Insert),
                op("animal", "sexo", Insert),
                op("animal", "nascimento", Insert),
                op("animal", "situacao", Insert),
                op("movimentacao", "animal_id", Insert),
                op("movimentacao", "lote_destino_id", Insert),
                op("movimentacao", "tipo", Insert),
                op("movimentacao", "data", Insert),
            ],
        },
        Acao {
            id: 2,
            nome: "Registrar pesagem".into(),
            descricao: String::new(),
            operacoes: vec![
                op("animal", "brinco", Select),
                op("pesagem", "animal_id", Insert),
                op("pesagem", "data", Insert),
                op("pesagem", "peso_kg", Insert),
                op("pesagem", "usuario_id", Insert),
            ],
        },
        Acao {
            id: 3,
            nome: "Aplicar vacina".into(),
            descricao: String::new(),
            operacoes: vec![
                op("animal", "brinco", Select),
                op("vacina", "carencia_dias", Select),
                op("aplicacao_vacina", "animal_id", Insert),
                op("aplicacao_vacina", "vacina_id", Insert),
                op("aplicacao_vacina", "data", Insert),
                op("aplicacao_vacina", "dose_ml", Insert),
            ],
        },
        Acao {
            id: 4,
            nome: "Trocar de lote".into(),
            descricao: String::new(),
            operacoes: vec![
                op("animal", "lote_id", Update),
                op("movimentacao", "lote_origem_id", Insert),
                op("movimentacao", "lote_destino_id", Insert),
                op("movimentacao", "tipo", Insert),
            ],
        },
        Acao {
            id: 5,
            nome: "Registrar venda".into(),
            descricao: String::new(),
            operacoes: vec![
                op("animal", "situacao", Update),
                op("animal", "lote_id", Update),
                op("movimentacao", "tipo", Insert),
                op("aplicacao_vacina", "data", Select),
                op("auditoria_evento", "operacao", Insert),
            ],
        },
        Acao {
            id: 6,
            nome: "Excluir pesagem errada".into(),
            descricao: String::new(),
            operacoes: vec![op("pesagem", "", Delete)],
        },
    ];
    let passo = |id: i64, ordem: i64, acao: i64| Passo {
        id,
        ordem,
        nome: String::new(),
        acao_id: Some(acao),
    };
    let fluxos = vec![
        Fluxo {
            id: 1,
            nome: "ATF".into(),
            descricao: "Acolhimento, triagem e formação de lote (fictício)".into(),
            passos: vec![
                passo(1, 0, 1),
                passo(2, 1, 2),
                passo(3, 2, 3),
                passo(4, 3, 4),
            ],
        },
        Fluxo {
            id: 2,
            nome: "Venda".into(),
            descricao: "Saída de animal vendido".into(),
            passos: vec![passo(5, 0, 2), passo(6, 1, 5)],
        },
    ];
    ProjetoCompleto {
        projeto: Projeto {
            id: 1,
            nome: NOME.into(),
            descricao: "Exemplo com dados fictícios".into(),
        },
        tabelas,
        fluxos,
        acoes,
        areas: vec![
            area(1, "Cadastros", "#2563EB"),
            area(2, "Movimentação", "#059669"),
            area(3, "Auditoria", "#9333EA"),
        ],
    }
}

// A área de cada tabela do exemplo
fn area_de(tabela: &str) -> &'static str {
    match tabela {
        "propriedade" | "lote" | "raca" | "vacina" | "usuario" => "Cadastros",
        "animal" | "pesagem" | "aplicacao_vacina" | "movimentacao" => "Movimentação",
        "auditoria_evento" => "Auditoria",
        _ => "",
    }
}

// Uma área do exemplo
fn area(id: i64, nome: &str, cor: &str) -> Area {
    Area {
        id,
        nome: nome.into(),
        cor: cor.into(),
        pai: String::new(),
        recolhida: false,
    }
}
// #endregion

// #region Gravação
// Grava o exemplo se o banco não tem projeto nenhum (devolve o id criado)
pub fn semear_se_vazio(db: &Db) -> Result<Option<i64>, String> {
    if !projetos::listar(db)?.is_empty() {
        return Ok(None);
    }
    gravar(db, &exemplo()).map(Some)
}

// Grava um projeto completo (com ids novos) e devolve o id
pub fn gravar(db: &Db, p: &ProjetoCompleto) -> Result<i64, String> {
    db.transaction(|db| -> Result<i64, String> {
        let id = projetos::criar(db, &p.projeto.nome, &p.projeto.descricao)?;
        for a in &p.areas {
            areas::criar(db, id, &a.nome, &a.cor, &a.pai)?;
        }
        for t in &p.tabelas {
            tabelas::criar(db, id, t)?;
        }
        let mut ids = std::collections::HashMap::new();
        for a in &p.acoes {
            let novo = fluxos::criar_acao(db, id, &a.nome, &a.descricao)?;
            ids.insert(a.id, novo);
            fluxos::salvar_acao(
                db,
                id,
                &Acao {
                    id: novo,
                    ..a.clone()
                },
            )?;
        }
        for f in &p.fluxos {
            let novo = fluxos::criar_fluxo(db, id, &f.nome, &f.descricao)?;
            let passos = f
                .passos
                .iter()
                .map(|s| Passo {
                    acao_id: s.acao_id.and_then(|a| ids.get(&a).copied()),
                    ..s.clone()
                })
                .collect();
            fluxos::salvar_fluxo(
                db,
                id,
                &Fluxo {
                    id: novo,
                    passos,
                    ..f.clone()
                },
            )?;
        }
        Ok(id)
    })
}
// #endregion

#[cfg(test)]
mod testes {
    use super::*;
    use crate::modulos::fluxos::dados::teste::banco_temporario;

    #[test]
    fn o_exemplo_grava_e_volta_igual() {
        let banco = banco_temporario("seed");
        let db = banco.db().unwrap();
        let id = semear_se_vazio(&db).unwrap().unwrap();
        assert!(semear_se_vazio(&db).unwrap().is_none(), "semeou duas vezes");
        let lido = projetos::carregar(&db, id).unwrap();
        let e = exemplo();
        assert_eq!(lido.tabelas.len(), e.tabelas.len());
        assert_eq!(lido.acoes.len(), e.acoes.len());
        assert_eq!(lido.fluxos.len(), e.fluxos.len());
        let animal = lido.tabela("animal").unwrap();
        assert_eq!(
            animal
                .campos
                .iter()
                .map(|c| c.nome.as_str())
                .collect::<Vec<_>>(),
            [
                "id",
                "brinco",
                "raca_id",
                "lote_id",
                "mae_id",
                "sexo",
                "nascimento",
                "situacao"
            ]
        );
        assert_eq!(animal.campo("raca_id").unwrap().fk_tabela, "raca");
        assert_eq!(animal.indices[0].campos, ["brinco"]);
        let atf = lido.fluxos.iter().find(|f| f.nome == "ATF").unwrap();
        assert_eq!(atf.passos.len(), 4);
        assert_eq!(
            lido.acao(atf.passos[0].acao_id.unwrap()).unwrap().nome,
            "Cadastrar novo animal"
        );
    }
}
