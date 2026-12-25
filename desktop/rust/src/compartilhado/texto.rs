//! Pequenos ajustes de texto usados em várias telas.

// #region Números
// Separador de milhar brasileiro: 1103628 → "1.103.628"
pub fn milhar(n: usize) -> String {
    let digitos = n.to_string();
    let mut saida = String::new();
    for (i, c) in digitos.chars().enumerate() {
        if i > 0 && (digitos.len() - i) % 3 == 0 {
            saida.push('.');
        }
        saida.push(c);
    }
    saida
}
// #endregion

// #region Plural
// "1 linha", "2 linhas", "0 linhas"
pub fn plural(n: usize, singular: &str, plural: &str) -> String {
    format!("{n} {}", if n == 1 { singular } else { plural })
}
// #endregion

// #region Linhas longas
// Um caminho para mensagem: inteiro até 200 caracteres; mais que isso, o começo e o fim (o
// fim diz qual arquivo; o corte do valor() tirava justamente ele)
pub fn caminho(texto: &str) -> String {
    let chars: Vec<char> = texto.chars().filter(|c| !c.is_control()).collect();
    if chars.len() <= 200 {
        return chars.into_iter().collect();
    }
    let inicio: String = chars[..40].iter().collect();
    let fim: String = chars[chars.len() - 150..].iter().collect();
    format!("{inicio}…{fim}")
}

// Corta um texto longo para uma lista: o começo, "…" e o tamanho total
pub fn encurtar(texto: &str, maximo: usize) -> String {
    let total = texto.chars().count();
    if total <= maximo {
        return texto.to_string();
    }
    let inicio: String = texto.chars().take(maximo.saturating_sub(1)).collect();
    format!("{inicio}… ({total} caracteres)")
}
// #endregion

// #region Valor digitado em mensagens
/// O tamanho máximo de um valor citado numa mensagem.
const VALOR_MAXIMO: usize = 60;

// O valor digitado pronto para entrar numa mensagem: controles e marcas invisíveis ou de
// direção (o RLO inverte o resto da frase) aparecem como \xNN ou <U+XXXX>, a quebra de linha
// como ↵, e o valor longo é cortado com o tamanho total
pub fn valor(texto: &str) -> String {
    let mut saida = String::new();
    for (i, c) in texto.chars().enumerate() {
        if i == VALOR_MAXIMO {
            saida.push_str(&format!("… ({} caracteres)", texto.chars().count()));
            break;
        }
        match c {
            '\n' => saida.push('↵'),
            c if c.is_control() && (c as u32) < 0x100 => {
                saida.push_str(&format!("\\x{:02X}", c as u32))
            }
            c if c.is_control() || invisivel(c) => saida.push_str(&format!("<U+{:04X}>", c as u32)),
            c => saida.push(c),
        }
    }
    saida
}

// Um caractere digitado pronto para a mensagem (o mesmo tratamento do valor)
pub fn caractere(c: char) -> String {
    valor(&c.to_string())
}

// Marcas sem desenho ou que mudam a direção do texto (bidi, ZWSP, BOM)
pub fn invisivel(c: char) -> bool {
    matches!(c as u32, 0x200B..=0x200F | 0x202A..=0x202E | 0x2060..=0x2069 | 0xFEFF | 0x061C | 0x00AD)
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
    // O separador de milhar
    #[test]
    fn separa_milhar() {
        assert_eq!(super::milhar(0), "0");
        assert_eq!(super::milhar(950), "950");
        assert_eq!(super::milhar(1_103_628), "1.103.628");
    }

    use super::*;

    #[test]
    fn valor_seguro_para_mensagem() {
        assert_eq!(valor("a\u{0}b\u{1b}[31m"), "a\\x00b\\x1B[31m");
        assert_eq!(valor("ç🙂\u{202e}x\ny"), "ç🙂<U+202E>x↵y");
        assert_eq!(valor("\u{7f}\u{feff}"), "\\x7F<U+FEFF>");
        assert!(valor(&"á".repeat(200)).ends_with("… (200 caracteres)"));
        assert_eq!(caractere('\t'), "\\x09");
    }

    #[test]
    fn plural_e_largura() {
        assert_eq!(plural(1, "linha", "linhas"), "1 linha");
        assert_eq!(plural(0, "linha", "linhas"), "0 linhas");
        assert_eq!(largura_normal("１２３ａＢ-x"), "123aB-x");
        assert_eq!(encurtar("abcdef", 4), "abc… (6 caracteres)");
        assert_eq!(encurtar("abc", 4), "abc");
    }
}
// #endregion
