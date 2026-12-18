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
    /// Só um dos dois tem quebra de linha no fim
    pub fim_diferente: bool,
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
    // A última linha sem "\n" não é uma linha diferente: compara as duas com o "\n" e avisa
    let sem_fim = |t: &str| !t.is_empty() && !t.ends_with('\n');
    let (falta_antigo, falta_novo) = (sem_fim(&antigo), sem_fim(&novo));
    let com_fim = |t: String, falta: bool| if falta { t + "\n" } else { t };
    let (antigo, novo) = (com_fim(antigo, falta_antigo), com_fim(novo, falta_novo));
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
    resultado.fim_diferente = falta_antigo != falta_novo;
    if falta_antigo != falta_novo {
        let qual = if falta_antigo { "antigo" } else { "novo" };
        resultado.texto.push_str(&format!(
            "\\ O texto {qual} não tem quebra de linha no fim\n"
        ));
    }
    resultado
}

// O resumo da linha de cima: +3 −1 =10
pub fn resumo(diferenca: &Diferenca) -> String {
    if diferenca.adicionadas + diferenca.removidas == 0 && diferenca.fim_diferente {
        return "Diferem só na quebra de linha do fim".to_string();
    }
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

    #[test]
    fn quebra_final_nao_vira_diferenca() {
        let d = comparar("a\nb\nc", "a\nB\nc\nd", false);
        assert_eq!(
            (d.adicionadas, d.removidas, d.iguais),
            (2, 1, 2),
            "{}",
            d.texto
        );
        let d = comparar("a", "a\n", false);
        assert_eq!((d.adicionadas, d.removidas), (0, 0));
        assert!(d.texto.contains("antigo não tem quebra"), "{}", d.texto);
    }

    #[test]
    fn so_a_quebra_do_fim_nao_e_igual() {
        let d = comparar("a", "a\n", false);
        assert_eq!(resumo(&d), "Diferem só na quebra de linha do fim");
        assert_eq!(
            resumo(&comparar("a\n", "a\n", false)),
            "Textos iguais (1 linha)"
        );
    }
}
// #endregion
