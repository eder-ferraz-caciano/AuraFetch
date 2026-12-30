//! "Como está × como vai ficar": compara o projeto atual com o resultado de uma proposta,
//! tabela por tabela e campo por campo.

use crate::modulos::fluxos::modelo::{Campo, Mudanca, ProjetoCompleto};

// #region Tipos
/// O que aconteceu com uma tabela ou um campo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Estado {
    Igual,
    /// Entrou (verde).
    Novo,
    /// Sai (riscado em vermelho).
    Removido,
    /// Mudou (amarelo).
    Alterado,
}

/// Um campo comparado: o de depois (ou o de antes, se saiu) e o de antes, se havia.
#[derive(Clone, Debug, PartialEq)]
pub struct CampoComparado {
    pub campo: Campo,
    pub antes: Option<Campo>,
    pub estado: Estado,
}

/// Uma tabela comparada, com os campos na ordem de depois e os que saíram no fim.
#[derive(Clone, Debug, PartialEq)]
pub struct TabelaComparada {
    pub nome: String,
    pub estado: Estado,
    pub campos: Vec<CampoComparado>,
    /// A área antes e depois (iguais: não mudou de área).
    pub area_antes: String,
    pub area_depois: String,
}

impl TabelaComparada {
    // Mudou de área
    pub fn mudou_de_area(&self) -> bool {
        self.estado != Estado::Novo
            && self.estado != Estado::Removido
            && self.area_antes != self.area_depois
    }
}
// #endregion

// #region Comparar
// Compara antes e depois; os campos renomeados por AlterarCampo contam como alterados
pub fn comparar(
    antes: &ProjetoCompleto,
    depois: &ProjetoCompleto,
    mudancas: &[Mudanca],
) -> Vec<TabelaComparada> {
    // (tabela, nome novo) → nome antigo
    let renomes: Vec<(String, String, String)> = mudancas
        .iter()
        .filter_map(|m| match m {
            Mudanca::AlterarCampo {
                tabela,
                campo,
                novo,
            } if &novo.nome != campo => Some((tabela.clone(), novo.nome.clone(), campo.clone())),
            _ => None,
        })
        .collect();
    let mut v = Vec::new();
    for d in &depois.tabelas {
        let Some(a) = antes.tabela(&d.nome) else {
            v.push(TabelaComparada {
                area_antes: String::new(),
                area_depois: d.area.clone(),
                nome: d.nome.clone(),
                estado: Estado::Novo,
                campos: d
                    .campos
                    .iter()
                    .map(|c| CampoComparado {
                        campo: c.clone(),
                        antes: None,
                        estado: Estado::Novo,
                    })
                    .collect(),
            });
            continue;
        };
        let mut campos = Vec::new();
        let mut usados: Vec<String> = Vec::new();
        for c in &d.campos {
            let nome_antes = renomes
                .iter()
                .find(|(t, n, _)| t == &d.nome && n == &c.nome)
                .map(|(_, _, a)| a.clone())
                .unwrap_or_else(|| c.nome.clone());
            match a.campo(&nome_antes) {
                Some(ca) => {
                    usados.push(nome_antes);
                    let igual = Campo {
                        id: 0,
                        ..ca.clone()
                    } == Campo { id: 0, ..c.clone() };
                    campos.push(CampoComparado {
                        campo: c.clone(),
                        antes: Some(ca.clone()),
                        estado: if igual {
                            Estado::Igual
                        } else {
                            Estado::Alterado
                        },
                    });
                }
                None => campos.push(CampoComparado {
                    campo: c.clone(),
                    antes: None,
                    estado: Estado::Novo,
                }),
            }
        }
        for ca in a.campos.iter().filter(|c| !usados.contains(&c.nome)) {
            campos.push(CampoComparado {
                campo: ca.clone(),
                antes: Some(ca.clone()),
                estado: Estado::Removido,
            });
        }
        let estado = if campos.iter().all(|c| c.estado == Estado::Igual)
            && a.descricao == d.descricao
            && a.area == d.area
        {
            Estado::Igual
        } else {
            Estado::Alterado
        };
        v.push(TabelaComparada {
            nome: d.nome.clone(),
            estado,
            campos,
            area_antes: a.area.clone(),
            area_depois: d.area.clone(),
        });
    }
    for a in antes
        .tabelas
        .iter()
        .filter(|a| depois.tabela(&a.nome).is_none())
    {
        v.push(TabelaComparada {
            area_antes: a.area.clone(),
            area_depois: a.area.clone(),
            nome: a.nome.clone(),
            estado: Estado::Removido,
            campos: a
                .campos
                .iter()
                .map(|c| CampoComparado {
                    campo: c.clone(),
                    antes: Some(c.clone()),
                    estado: Estado::Removido,
                })
                .collect(),
        });
    }
    v
}

// As áreas que a proposta cria (o desenho as marca de verde)
pub fn areas_novas(antes: &ProjetoCompleto, depois: &ProjetoCompleto) -> Vec<String> {
    depois
        .areas
        .iter()
        .filter(|a| antes.area(&a.nome).is_none())
        .map(|a| a.nome.clone())
        .collect()
}

// O projeto sobreposto: o de depois, com as tabelas e os campos que saem ainda dentro
pub fn sobreposto(depois: &ProjetoCompleto, comparacao: &[TabelaComparada]) -> ProjetoCompleto {
    let mut p = depois.clone();
    p.tabelas = comparacao
        .iter()
        .map(|t| {
            let base = depois.tabela(&t.nome).cloned().unwrap_or_else(|| {
                crate::modulos::fluxos::modelo::Tabela {
                    nome: t.nome.clone(),
                    ..Default::default()
                }
            });
            crate::modulos::fluxos::modelo::Tabela {
                campos: t.campos.iter().map(|c| c.campo.clone()).collect(),
                ..base
            }
        })
        .collect();
    p
}

// As marcas para o desenho: tabela → (estado, campo → estado); `lado` filtra o que aparece
// (Some(true): só o que entra ou muda; Some(false): só o que sai; None: tudo)
pub fn marcas(
    comparacao: &[TabelaComparada],
    lado: Option<bool>,
) -> std::collections::HashMap<String, (Estado, std::collections::HashMap<String, Estado>)> {
    let vale = |e: Estado| match lado {
        None => e != Estado::Igual,
        Some(true) => matches!(e, Estado::Novo | Estado::Alterado),
        Some(false) => e == Estado::Removido,
    };
    comparacao
        .iter()
        .filter_map(|t| {
            let campos: std::collections::HashMap<String, Estado> = t
                .campos
                .iter()
                .filter(|c| vale(c.estado))
                .map(|c| {
                    (
                        if c.estado == Estado::Alterado {
                            c.campo.nome.clone()
                        } else {
                            c.campo.nome.clone()
                        },
                        c.estado,
                    )
                })
                .collect();
            let estado = if vale(t.estado) {
                t.estado
            } else {
                Estado::Igual
            };
            (estado != Estado::Igual || !campos.is_empty())
                .then(|| (t.nome.clone(), (estado, campos)))
        })
        .collect()
}
// #endregion

#[cfg(test)]
mod testes {
    use super::*;
    use crate::modulos::fluxos::dados::propostas::aplicar;
    use crate::modulos::fluxos::seed;

    #[test]
    fn nova_tabela_campo_removido_e_campo_alterado() {
        let antes = seed::exemplo();
        let mudancas = vec![
            Mudanca::NovaTabela {
                tabela: "tratamento".into(),
                descricao: None,
                campos: vec![Campo {
                    nome: "id".into(),
                    tipo: "serial".into(),
                    pk: true,
                    ..Default::default()
                }],
                area: None,
            },
            Mudanca::RemoverCampo {
                tabela: "animal".into(),
                campo: "mae_id".into(),
            },
            Mudanca::AlterarCampo {
                tabela: "animal".into(),
                campo: "sexo".into(),
                novo: Campo {
                    nome: "sexo_animal".into(),
                    tipo: "varchar(1)".into(),
                    ..Default::default()
                },
            },
        ];
        let depois = aplicar(&antes, &mudancas).unwrap();
        let r = comparar(&antes, &depois, &mudancas);
        assert_eq!(
            r.iter().find(|t| t.nome == "tratamento").unwrap().estado,
            Estado::Novo
        );
        let animal = r.iter().find(|t| t.nome == "animal").unwrap();
        assert_eq!(animal.estado, Estado::Alterado);
        assert_eq!(
            animal
                .campos
                .iter()
                .find(|c| c.campo.nome == "mae_id")
                .unwrap()
                .estado,
            Estado::Removido
        );
        let sexo = animal
            .campos
            .iter()
            .find(|c| c.campo.nome == "sexo_animal")
            .unwrap();
        assert_eq!(sexo.estado, Estado::Alterado);
        assert_eq!(sexo.antes.as_ref().unwrap().nome, "sexo");
        assert_eq!(
            r.iter().find(|t| t.nome == "raca").unwrap().estado,
            Estado::Igual
        );
    }
}
