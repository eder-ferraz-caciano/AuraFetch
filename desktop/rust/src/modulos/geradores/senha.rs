//! Senhas aleatórias com o gerador seguro do sistema, sorteando cada caractere de forma
//! uniforme (o app antigo usava `% tamanho`, que puxava alguns caracteres mais que outros),
//! e garantindo ao menos um de cada grupo escolhido.

use rand::Rng;
use rand::seq::{IndexedRandom, SliceRandom};

// #region Tipos
/// Os grupos de caracteres que a tela liga e desliga.
#[derive(Debug, Clone, Copy)]
pub struct Grupos {
    pub minusculas: bool,
    pub maiusculas: bool,
    pub numeros: bool,
    pub simbolos: bool,
    pub sem_ambiguos: bool,
}

const MINUSCULAS: &str = "abcdefghijklmnopqrstuvwxyz";
const MAIUSCULAS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const NUMEROS: &str = "0123456789";
const SIMBOLOS: &str = "!@#$%&*()-_=+[]{};:,.<>?/";
const AMBIGUOS: &str = "Il1O0o";
// #endregion

// #region Geração
// Gera `quantidade` senhas de `tamanho` caracteres
pub fn gerar(grupos: Grupos, tamanho: usize, quantidade: usize) -> Result<Vec<String>, String> {
    let conjuntos = conjuntos(grupos);
    if conjuntos.is_empty() {
        return Err("Escolha ao menos um tipo de caractere.".into());
    }
    let tamanho = tamanho.clamp(4, 256);
    if tamanho < conjuntos.len() {
        return Err("O tamanho é menor que o número de grupos escolhidos.".into());
    }
    let todos: Vec<char> = conjuntos.concat();
    let mut rng = rand::rng();
    let mut senhas = Vec::new();
    for _ in 0..quantidade.clamp(1, 100) {
        let mut senha: Vec<char> = conjuntos
            .iter()
            .filter_map(|c| c.choose(&mut rng).copied())
            .collect();
        while senha.len() < tamanho {
            senha.push(todos[rng.random_range(0..todos.len())]);
        }
        senha.shuffle(&mut rng);
        senhas.push(senha.into_iter().collect());
    }
    Ok(senhas)
}

// Entropia em bits e o rótulo de força
pub fn forca(grupos: Grupos, tamanho: usize) -> (u32, &'static str) {
    let alfabeto = conjuntos(grupos).iter().map(Vec::len).sum::<usize>();
    if alfabeto == 0 {
        return (0, "—");
    }
    let bits = (tamanho as f64 * (alfabeto as f64).log2()).floor() as u32;
    let rotulo = match bits {
        0..28 => "fraca",
        28..50 => "média",
        50..80 => "forte",
        _ => "muito forte",
    };
    (bits, rotulo)
}
// #endregion

// #region Auxiliares
// Os grupos ligados, já sem os ambíguos se pedido
fn conjuntos(grupos: Grupos) -> Vec<Vec<char>> {
    [
        (grupos.minusculas, MINUSCULAS),
        (grupos.maiusculas, MAIUSCULAS),
        (grupos.numeros, NUMEROS),
        (grupos.simbolos, SIMBOLOS),
    ]
    .into_iter()
    .filter(|(ligado, _)| *ligado)
    .map(|(_, c)| {
        c.chars()
            .filter(|ch| !(grupos.sem_ambiguos && AMBIGUOS.contains(*ch)))
            .collect::<Vec<char>>()
    })
    .filter(|c| !c.is_empty())
    .collect()
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    const TODOS: Grupos = Grupos {
        minusculas: true,
        maiusculas: true,
        numeros: true,
        simbolos: true,
        sem_ambiguos: true,
    };

    #[test]
    fn tem_um_de_cada_e_tamanho_certo() {
        for senha in gerar(TODOS, 8, 50).unwrap() {
            assert_eq!(senha.chars().count(), 8);
            assert!(senha.chars().any(|c| c.is_ascii_lowercase()));
            assert!(senha.chars().any(|c| c.is_ascii_uppercase()));
            assert!(senha.chars().any(|c| c.is_ascii_digit()));
            assert!(senha.chars().any(|c| SIMBOLOS.contains(c)));
            assert!(!senha.chars().any(|c| AMBIGUOS.contains(c)));
        }
    }

    #[test]
    fn forca_e_erros() {
        assert_eq!(forca(TODOS, 20).1, "muito forte");
        let nada = Grupos {
            minusculas: false,
            maiusculas: false,
            numeros: false,
            simbolos: false,
            sem_ambiguos: false,
        };
        assert!(gerar(nada, 10, 1).is_err());
    }
}
// #endregion
