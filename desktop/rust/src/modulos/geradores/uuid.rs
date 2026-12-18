//! UUIDs v1 (tempo + nó aleatório, sem o MAC da máquina), v4 (aleatório) e v7 (ordenável
//! pelo tempo).

use uuid::Uuid;

// #region Tipos
/// As versões, na ordem do combo da tela.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Versao {
    V1,
    V4,
    V7,
}

pub const VERSOES: [(&str, Versao); 3] = [
    ("v4 — aleatório", Versao::V4),
    ("v7 — ordenável pelo tempo", Versao::V7),
    ("v1 — tempo + nó aleatório", Versao::V1),
];

/// O formato da saída.
#[derive(Debug, Clone, Copy, Default)]
pub struct Formato {
    pub maiusculas: bool,
    pub sem_hifens: bool,
}
// #endregion

// #region Geração
// Gera `quantidade` UUIDs (1 a 1000), um por linha
pub fn gerar(versao: Versao, quantidade: usize, formato: Formato) -> Vec<String> {
    (0..quantidade.clamp(1, 1000))
        .map(|_| {
            let id = match versao {
                Versao::V4 => Uuid::new_v4(),
                Versao::V7 => Uuid::now_v7(),
                Versao::V1 => Uuid::now_v1(&rand::random::<[u8; 6]>()),
            };
            let texto = if formato.sem_hifens {
                id.simple().to_string()
            } else {
                id.hyphenated().to_string()
            };
            if formato.maiusculas {
                texto.to_uppercase()
            } else {
                texto
            }
        })
        .collect()
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn versoes_e_formato() {
        for (_, versao) in VERSOES {
            let lista = gerar(versao, 3, Formato::default());
            assert_eq!(lista.len(), 3);
            let id = Uuid::parse_str(&lista[0]).unwrap();
            let esperada = match versao {
                Versao::V1 => 1,
                Versao::V4 => 4,
                Versao::V7 => 7,
            };
            assert_eq!(id.get_version_num(), esperada);
        }
        let curto = gerar(
            Versao::V4,
            1,
            Formato {
                maiusculas: true,
                sem_hifens: true,
            },
        )
        .remove(0);
        assert!(curto.len() == 32 && !curto.contains('-') && curto == curto.to_uppercase());
    }

    #[test]
    fn v7_sai_em_ordem() {
        let lista = gerar(Versao::V7, 50, Formato::default());
        let mut ordenada = lista.clone();
        ordenada.sort();
        assert_eq!(lista, ordenada);
    }
}
// #endregion
