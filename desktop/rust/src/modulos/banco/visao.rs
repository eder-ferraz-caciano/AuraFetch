//! O layout salvo de cada projeto (a posição dos cards, as ocultas, as compactas e as opções),
//! guardado à parte do schema: reler o banco mantém o desenho arrumado pelo usuário.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::modulos::banco::modelo::{Diagrama, Opcoes};

// #region Tipos
/// O layout de um projeto.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Visao {
    pub opcoes: Opcoes,
    pub cards: BTreeMap<String, Card>,
}

/// Onde e como fica um card.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Card {
    pub x: f32,
    pub y: f32,
    pub oculta: bool,
    pub compacta: bool,
}
// #endregion

// #region Guardar e aplicar
// O layout atual do diagrama
pub fn extrair(diagrama: &Diagrama) -> Visao {
    Visao {
        opcoes: diagrama.opcoes.clone(),
        cards: diagrama
            .tabelas
            .iter()
            .map(|t| {
                (
                    t.id(),
                    Card {
                        x: t.x,
                        y: t.y,
                        oculta: t.oculta,
                        compacta: t.compacta,
                    },
                )
            })
            .collect(),
    }
}

// Aplica o layout salvo; devolve quantas tabelas ficaram sem posição (novas no banco)
pub fn aplicar(diagrama: &mut Diagrama, visao: &Visao) -> usize {
    diagrama.opcoes = visao.opcoes.clone();
    let mut sem_posicao = 0;
    for t in &mut diagrama.tabelas {
        match visao.cards.get(&t.id()) {
            Some(c) => {
                t.x = c.x;
                t.y = c.y;
                t.oculta = c.oculta;
                t.compacta = c.compacta;
            }
            None => sem_posicao += 1,
        }
    }
    sem_posicao
}

// A chave do layout nas preferências
pub fn chave(projeto: &str) -> String {
    format!("layout:{projeto}")
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;
    use crate::modulos::banco::modelo::Tabela;

    #[test]
    fn ida_e_volta_com_tabela_nova() {
        let mut d = Diagrama {
            tabelas: vec![Tabela {
                nome: "a".into(),
                x: 10.0,
                y: 20.0,
                oculta: true,
                ..Default::default()
            }],
            ..Default::default()
        };
        d.opcoes.plural = false;
        let v = extrair(&d);
        let mut relido = Diagrama {
            tabelas: vec![
                Tabela {
                    nome: "a".into(),
                    ..Default::default()
                },
                Tabela {
                    nome: "b".into(),
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        assert_eq!(aplicar(&mut relido, &v), 1);
        assert_eq!(
            (
                relido.tabelas[0].x,
                relido.tabelas[0].y,
                relido.tabelas[0].oculta
            ),
            (10.0, 20.0, true)
        );
        assert!(!relido.opcoes.plural);
    }
}
// #endregion
