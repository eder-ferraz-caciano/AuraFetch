//! Codificar e decodificar texto: Base64 (normal e para URL), URL (percent-encoding) e
//! hexadecimal. No app antigo, Base64 e URL eram duas telas iguais duplicadas.

use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};

// #region Tipos
/// Os formatos, na ordem do combo da tela.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Formato {
    Base64,
    Base64Url,
    Url,
    Hex,
}

pub const FORMATOS: [(&str, Formato); 4] = [
    ("Base64", Formato::Base64),
    ("Base64 (URL)", Formato::Base64Url),
    ("URL (percent)", Formato::Url),
    ("Hexadecimal", Formato::Hex),
];
// #endregion

// #region Conversão
// Codifica o texto (UTF-8) no formato
pub fn codificar(texto: &str, formato: Formato) -> String {
    let bytes = texto.as_bytes();
    match formato {
        Formato::Base64 => STANDARD.encode(bytes),
        Formato::Base64Url => URL_SAFE_NO_PAD.encode(bytes),
        Formato::Url => bytes
            .iter()
            .map(|&b| {
                if nao_reservado(b) {
                    (b as char).to_string()
                } else {
                    format!("%{b:02X}")
                }
            })
            .collect(),
        Formato::Hex => bytes.iter().map(|b| format!("{b:02x}")).collect(),
    }
}

// Decodifica para texto; bytes que não são UTF-8 viram erro
pub fn decodificar(texto: &str, formato: Formato) -> Result<String, String> {
    let limpo: String = texto.chars().filter(|c| !c.is_whitespace()).collect();
    // O caractere que não é Base64 aparece como foi digitado (o decodificador só vê bytes)
    if matches!(formato, Formato::Base64 | Formato::Base64Url) {
        let url = formato == Formato::Base64Url;
        let aceito = |c: char| {
            c.is_ascii_alphanumeric()
                || c == '='
                || if url {
                    "-_".contains(c)
                } else {
                    "+/".contains(c)
                }
        };
        if let Some((posicao, c)) = limpo.chars().enumerate().find(|(_, c)| !aceito(*c)) {
            let mostrado = crate::compartilhado::texto::caractere(c);
            return Err(format!(
                "Base64 inválido: o caractere \"{mostrado}\" (posição {}) não existe em Base64{}.",
                posicao + 1,
                if url { " URL" } else { "" }
            ));
        }
    }
    let bytes = match formato {
        Formato::Base64 => STANDARD.decode(
            limpo.trim_end_matches('=').to_string()
                + &"=".repeat((4 - limpo.trim_end_matches('=').len() % 4) % 4),
        ),
        Formato::Base64Url => URL_SAFE_NO_PAD.decode(limpo.trim_end_matches('=')),
        Formato::Url => return decodificar_url(texto),
        Formato::Hex => return decodificar_hex(&limpo),
    }
    .map_err(|e| erro_base64(&e))?;
    String::from_utf8(bytes).map_err(|_| "O conteúdo não é texto UTF-8 (é binário).".to_string())
}
// #endregion

// #region Auxiliares
// Os caracteres que o encodeURIComponent deixa como estão
fn nao_reservado(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b)
}

// Desfaz o %XX (e o + como espaço, comum em formulários)
fn decodificar_url(texto: &str) -> Result<String, String> {
    let bytes = texto.as_bytes();
    let mut saida = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' => {
                // O % é ASCII: i está numa fronteira de caractere, e os 2 seguintes são lidos
                // como caracteres (um "ç" depois do % não pode ser fatiado no meio)
                let seguintes: String = texto[i + 1..].chars().take(2).collect();
                let valido =
                    seguintes.len() == 2 && seguintes.chars().all(|c| c.is_ascii_hexdigit());
                if !valido {
                    return Err(format!(
                        "\"%{}\" não é um código %XX: depois do % vêm 2 dígitos hexadecimais (0-9, A-F).",
                        crate::compartilhado::texto::valor(&seguintes)
                    ));
                }
                saida.push(u8::from_str_radix(&seguintes, 16).unwrap_or_default());
                i += 3;
            }
            b'+' => {
                saida.push(b' ');
                i += 1;
            }
            b => {
                saida.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8(saida).map_err(|_| "O resultado não é texto UTF-8.".to_string())
}

// Hex em pares para texto (aceita o prefixo 0x no começo)
fn decodificar_hex(texto: &str) -> Result<String, String> {
    let texto = texto
        .strip_prefix("0x")
        .or_else(|| texto.strip_prefix("0X"))
        .unwrap_or(texto);
    // Confere caractere a caractere antes de fatiar: só então os índices são de 1 byte
    if let Some((posicao, c)) = texto
        .chars()
        .enumerate()
        .find(|(_, c)| !c.is_ascii_hexdigit())
    {
        let mostrado = crate::compartilhado::texto::caractere(c);
        let dica = if c == 'x' || c == 'X' {
            " (o 0x só vale no começo)"
        } else {
            ""
        };
        return Err(format!(
            "\"{mostrado}\" (posição {}) não é dígito hexadecimal (0-9, A-F){dica}.",
            posicao + 1
        ));
    }
    if texto.len() % 2 != 0 {
        return Err(format!(
            "Hexadecimal com número ímpar de dígitos ({}): cada byte são 2.",
            texto.len()
        ));
    }
    let bytes: Vec<u8> = (0..texto.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&texto[i..i + 2], 16).unwrap_or_default())
        .collect();
    String::from_utf8(bytes).map_err(|_| "O resultado não é texto UTF-8.".to_string())
}
// #endregion

// #region Erros
// O erro do decodificador de Base64 em português
fn erro_base64(erro: &base64::DecodeError) -> String {
    use base64::DecodeError::*;
    match erro {
        InvalidByte(posicao, byte) => format!(
            "Base64 inválido: o caractere \"{}\" (posição {}) não existe em Base64.",
            char::from(*byte),
            posicao + 1
        ),
        InvalidLength(_) => {
            "Base64 inválido: o tamanho não fecha (faltam ou sobram caracteres).".into()
        }
        InvalidLastSymbol(posicao, _) => format!(
            "Base64 inválido: o último caractere (posição {}) não fecha o texto.",
            posicao + 1
        ),
        InvalidPadding => "Base64 inválido: os \"=\" do fim estão errados.".into(),
    }
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn ida_e_volta_em_todos_os_formatos() {
        let texto = "Olá, mundo! a+b=c/d?é";
        for (_, formato) in FORMATOS {
            assert_eq!(
                decodificar(&codificar(texto, formato), formato).unwrap(),
                texto,
                "{formato:?}"
            );
        }
    }

    #[test]
    fn valores_conhecidos_e_erros() {
        assert_eq!(codificar("Olá", Formato::Base64), "T2zDoQ==");
        assert_eq!(decodificar("T2zDoQ", Formato::Base64).unwrap(), "Olá");
        assert_eq!(codificar("a b&c", Formato::Url), "a%20b%26c");
        assert_eq!(decodificar("a+b%20c", Formato::Url).unwrap(), "a b c");
        assert!(decodificar("%zz", Formato::Url).is_err());
        assert!(decodificar("abc", Formato::Hex).is_err());
        assert!(decodificar("/w==", Formato::Base64).is_err());
    }

    #[test]
    fn erros_mostram_o_que_foi_digitado() {
        assert_eq!(
            decodificar("ação", Formato::Hex).unwrap_err(),
            "\"ç\" (posição 2) não é dígito hexadecimal (0-9, A-F)."
        );
        assert!(
            decodificar("4ç", Formato::Hex)
                .unwrap_err()
                .starts_with("\"ç\"")
        );
        assert_eq!(decodificar("0x41", Formato::Hex).unwrap(), "A");
        assert!(
            decodificar("ação", Formato::Base64)
                .unwrap_err()
                .contains("\"ç\" (posição 2)")
        );
        assert!(
            decodificar("%%%zz", Formato::Url)
                .unwrap_err()
                .starts_with("\"%%%\"")
        );
        assert!(
            decodificar("%ç1", Formato::Url)
                .unwrap_err()
                .starts_with("\"%ç1\"")
        );
    }
}
// #endregion
