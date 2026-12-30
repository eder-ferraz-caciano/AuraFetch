//! Dobra de texto para comparar nomes: NFKC (tira largura total), sem invisíveis, minúsculas e
//! as letras cirílicas e gregas que parecem latinas trocadas pelas latinas ("prоd" = "prod").

use unicode_normalization::UnicodeNormalization;

// #region Dobra
// O texto pronto para comparar com uma palavra latina
pub fn dobrar(texto: &str) -> String {
    texto
        .nfkd()
        .filter(|c| !c.is_control() && !invisivel(*c))
        .flat_map(char::to_lowercase)
        .map(latina)
        .collect()
}

// Caractere que não aparece (ou só muda o vizinho): formatação, marca combinante, tag, preenchedor
pub fn invisivel(c: char) -> bool {
    unicode_normalization::char::is_combining_mark(c)
        || matches!(c as u32,
            0x00AD | 0x034F | 0x061C | 0x115F | 0x1160 | 0x17B4 | 0x17B5 | 0x180B..=0x180F | 0x200B..=0x200F
            | 0x202A..=0x202E | 0x2060..=0x206F | 0x3164 | 0xFE00..=0xFE0F | 0xFEFF | 0xFFA0 | 0xFFF0..=0xFFFB | 0x2800 | 0x13430..=0x1343F | 0x1BCA0..=0x1BCA3
            | 0x1D173..=0x1D17A | 0xE0000..=0xE007F | 0xE0100..=0xE01EF)
}

// A latina que a letra imita (ou ela mesma)
fn latina(c: char) -> char {
    match c {
        'а' | 'α' => 'a',
        'в' | 'β' => 'b',
        'с' | 'ϲ' => 'c',
        'ԁ' => 'd',
        'е' | 'ё' | 'ε' => 'e',
        'һ' => 'h',
        'і' | 'ї' | 'ι' => 'i',
        'ј' => 'j',
        'к' | 'κ' => 'k',
        'м' => 'm',
        'п' | 'η' => 'n',
        'о' | 'ο' | 'σ' => 'o',
        'р' | 'ρ' => 'p',
        'ԛ' => 'q',
        'г' => 'r',
        'ѕ' => 's',
        'т' | 'τ' => 't',
        'υ' => 'u',
        'ѵ' | 'ν' => 'v',
        'ш' | 'ω' => 'w',
        'х' | 'χ' => 'x',
        'у' | 'γ' => 'y',
        'ᴢ' => 'z',
        outro => outro,
    }
}
// #endregion

#[cfg(test)]
mod testes {
    #[test]
    fn dobra_homoglifos() {
        assert_eq!(super::dobrar("prоd"), "prod");
        assert_eq!(super::dobrar("ｐｒｏｄ"), "prod");
        assert_eq!(super::dobrar("Аuthorization"), "authorization");
        assert_eq!(super::dobrar("p\u{2060}rd"), "prd");
        for x in ["\u{E0020}", "\u{3164}", "\u{FFA0}", "\u{115F}", "\u{061C}", "\u{17B4}", "\u{E0100}", "\u{0301}"] {
            assert_eq!(super::dobrar(&format!("pr{x}od")), "prod", "{x:?}");
        }
    }
}
