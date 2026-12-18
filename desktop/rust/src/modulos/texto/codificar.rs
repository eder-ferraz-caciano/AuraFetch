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
                let hex = bytes
                    .get(i + 1..i + 3)
                    .and_then(|h| std::str::from_utf8(h).ok())
                    .ok_or("% sem os dois dígitos no fim")?;
                saida.push(
                    u8::from_str_radix(hex, 16).map_err(|_| format!("%{hex} não é hexadecimal"))?,
                );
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

// Hex em pares para texto
fn decodificar_hex(texto: &str) -> Result<String, String> {
    if texto.len() % 2 != 0 {
        return Err("Hexadecimal com número ímpar de dígitos.".into());
    }
    let bytes = (0..texto.len())
        .step_by(2)
        .map(|i| {
            u8::from_str_radix(&texto[i..i + 2], 16)
                .map_err(|_| format!("\"{}\" não é hexadecimal", &texto[i..i + 2]))
        })
        .collect::<Result<Vec<u8>, String>>()?;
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
}
// #endregion
