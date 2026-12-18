//! Contagem de tokens com o vocabulário o200k (o dos modelos atuais da OpenAI). Para o
//! Claude a conta é aproximada, mas serve de ordem de grandeza.

use std::sync::OnceLock;

use tiktoken_rs::CoreBPE;

// #region Contagem
// Quantos tokens o texto tem (o vocabulário é carregado uma vez só)
pub fn contar_tokens(texto: &str) -> usize {
    static VOCABULARIO: OnceLock<Option<CoreBPE>> = OnceLock::new();
    match VOCABULARIO.get_or_init(|| tiktoken_rs::o200k_base().ok()) {
        Some(bpe) => bpe.encode_ordinary(texto).len(),
        // Sem o vocabulário, a regra de bolso: ~4 caracteres por token
        None => texto.chars().count().div_ceil(4),
    }
}

// Número curto para a tela: 950, 12,3 mil, 1,2 mi
pub fn formatar_tokens(n: usize) -> String {
    match n {
        0..1_000 => n.to_string(),
        1_000..1_000_000 => format!("{:.1} mil", n as f64 / 1_000.0).replace('.', ","),
        _ => format!("{:.1} mi", n as f64 / 1_000_000.0).replace('.', ","),
    }
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn conta_e_formata() {
        assert!(contar_tokens("olá, mundo") > 0);
        assert_eq!(formatar_tokens(950), "950");
        assert_eq!(formatar_tokens(12_345), "12,3 mil");
        assert_eq!(formatar_tokens(1_250_000), "1,2 mi");
    }
}
// #endregion
