//! Pequenos ajustes de texto usados em várias telas.

// #region Plural
// "1 linha", "2 linhas", "0 linhas"
pub fn plural(n: usize, singular: &str, plural: &str) -> String {
    format!("{n} {}", if n == 1 { singular } else { plural })
}
// #endregion

// #region Dígitos largos
// Troca dígitos e letras de largura total (１２３ＡＢ) pelos comuns (123AB)
pub fn largura_normal(texto: &str) -> String {
    texto
        .chars()
        .map(|c| match c {
            '\u{FF10}'..='\u{FF19}' | '\u{FF21}'..='\u{FF3A}' | '\u{FF41}'..='\u{FF5A}' => {
                char::from_u32(c as u32 - 0xFEE0).unwrap_or(c)
            }
            _ => c,
        })
        .collect()
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn plural_e_largura() {
        assert_eq!(plural(1, "linha", "linhas"), "1 linha");
        assert_eq!(plural(0, "linha", "linhas"), "0 linhas");
        assert_eq!(largura_normal("１２３ａＢ-x"), "123aB-x");
    }
}
// #endregion
