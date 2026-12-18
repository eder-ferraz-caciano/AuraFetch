//! Diferença entre dois textos, linha a linha, no formato unificado (+ e -), com a opção de
//! ignorar os espaços no fim das linhas.

use crate::compartilhado::texto::plural;
use similar::{ChangeTag, TextDiff};

// #region Tipos
/// O resultado: o texto com + e - e a contagem de cada tipo de linha.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Diferenca {
    pub texto: String,
    pub adicionadas: usize,
    pub removidas: usize,
    pub iguais: usize,
}
// #endregion

// #region Comparação
// Compara o texto antigo com o novo
pub fn comparar(antigo: &str, novo: &str, ignorar_espacos_finais: bool) -> Diferenca {
    let (antigo, novo) = if ignorar_espacos_finais {
        (sem_espacos_finais(antigo), sem_espacos_finais(novo))
    } else {
        (antigo.to_string(), novo.to_string())
    };
    let diff = TextDiff::from_lines(&antigo, &novo);
    let mut resultado = Diferenca::default();
    for mudanca in diff.iter_all_changes() {
        let (sinal, contador) = match mudanca.tag() {
            ChangeTag::Insert => ("+ ", &mut resultado.adicionadas),
            ChangeTag::Delete => ("- ", &mut resultado.removidas),
            ChangeTag::Equal => ("  ", &mut resultado.iguais),
        };
        *contador += 1;
        resultado.texto.push_str(sinal);
        resultado
            .texto
            .push_str(mudanca.value().trim_end_matches(['\n', '\r']));
        resultado.texto.push('\n');
    }
    resultado
}

// O resumo da linha de cima: +3 −1 =10
pub fn resumo(diferenca: &Diferenca) -> String {
    if diferenca.adicionadas + diferenca.removidas == 0 {
        return format!(
            "Textos iguais ({})",
            crate::compartilhado::texto::plural(diferenca.iguais, "linha", "linhas")
        );
    }
    format!(
        "+{} · −{} · {}",
        plural(diferenca.adicionadas, "adicionada", "adicionadas"),
        plural(diferenca.removidas, "removida", "removidas"),
        plural(diferenca.iguais, "igual", "iguais")
    )
}
// #endregion

// #region Auxiliares
// Tira os espaços do fim de cada linha
fn sem_espacos_finais(texto: &str) -> String {
    texto
        .lines()
        .map(str::trim_end)
        .collect::<Vec<_>>()
        .join("\n")
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn marca_as_linhas() {
        let d = comparar("a\nb\nc\n", "a\nB\nc\nd\n", false);
        assert_eq!(d.texto, "  a\n- b\n+ B\n  c\n+ d\n");
        assert_eq!((d.adicionadas, d.removidas, d.iguais), (2, 1, 2));
    }

    #[test]
    fn ignora_espacos_finais() {
        assert_eq!(comparar("a  \nb", "a\nb", true).removidas, 0);
        assert_eq!(comparar("a  \nb", "a\nb", false).removidas, 1);
    }
}
// #endregion
