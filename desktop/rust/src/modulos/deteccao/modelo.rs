//! O modelo de detecção: YOLOX-tiny (Megvii, licença Apache-2.0), treinado no COCO (80
//! classes). Não vem no app nem no repositório: o usuário baixa uma vez (o comando está no
//! README) para a pasta de dados, e o app confere o SHA-256 antes de usar.
//! YOLOv5/v8 ficaram de fora de propósito: são AGPL-3.0 e contaminariam o app distribuído.

use std::path::{Path, PathBuf};

// #region Origem
/// O nome do arquivo na pasta de dados.
pub const ARQUIVO: &str = "yolox_tiny.onnx";
/// De onde baixar (release oficial do YOLOX no GitHub).
pub const URL: &str =
    "https://github.com/Megvii-BaseDetection/YOLOX/releases/download/0.1.1rc0/yolox_tiny.onnx";
/// A licença do modelo.
pub const LICENCA: &str = "Apache-2.0 (YOLOX, Megvii)";
/// O SHA-256 esperado do arquivo (o do release 0.1.1rc0, 20.219.662 bytes). Fixo: outro arquivo
/// com o mesmo nome é recusado antes de chegar ao ONNX Runtime.
pub const SHA256: &str = "427cc366d34e27ff7a03e2899b5e3671425c262ea2291f88bb942bc1cc70b0f7";

/// Outro hash aceito, só por código (os testes de tela usam um modelo minúsculo gerado na
/// hora). Não há variável de ambiente nem arquivo que mude isso: na máquina do usuário vale
/// sempre o SHA256 fixo.
static HASH_DE_TESTE: std::sync::OnceLock<String> = std::sync::OnceLock::new();

// Aceita o modelo de teste com este hash (chamado só pelos testes)
#[doc(hidden)]
pub fn aceitar_modelo_de_teste(hash: &str) {
    let _ = HASH_DE_TESTE.set(hash.to_string());
}

// O hash que o modelo tem de ter: o fixo, ou o de teste se um teste o definiu
fn esperado() -> &'static str {
    HASH_DE_TESTE.get().map(String::as_str).unwrap_or(SHA256)
}
// #endregion

// #region Local
// A pasta dos modelos dentro da pasta de dados do app
pub fn pasta() -> Result<PathBuf, String> {
    Ok(crate::modulos::http::armazenamento::pasta_dados()?.join("modelos"))
}

// O caminho do modelo (exista ou não)
pub fn caminho() -> Result<PathBuf, String> {
    Ok(pasta()?.join(ARQUIVO))
}

// O modelo, conferido: Err diz o que fazer (baixar, ou baixar de novo se o hash não bate)
pub fn conferido() -> Result<PathBuf, String> {
    let arquivo = caminho()?;
    if !arquivo.is_file() {
        return Err(format!(
            "Falta o modelo YOLOX-tiny (Apache-2.0). O comando que baixa está no README, em \"Detecção de objetos\"; o arquivo vai em {}",
            arquivo.display()
        ));
    }
    conferir_hash(&arquivo, esperado())?;
    Ok(arquivo)
}

// Confere o SHA-256 do arquivo (esperado vazio: só calcula)
pub fn conferir_hash(arquivo: &Path, esperado: &str) -> Result<String, String> {
    use sha2::Digest;
    let bytes = std::fs::read(arquivo).map_err(|e| {
        format!(
            "Não li o modelo: {}",
            crate::compartilhado::arquivo::erro(&e)
        )
    })?;
    let hash = format!("{:x}", sha2::Sha256::digest(&bytes));
    if !esperado.is_empty() && hash != esperado {
        return Err(format!(
            "Modelo recusado: o arquivo não é o YOLOX-tiny esperado e não foi carregado. Apague {} e baixe de novo pelo comando do README. (SHA-256 {}…, esperado {}…)",
            arquivo.display(),
            &hash[..12],
            &esperado[..12.min(esperado.len())]
        ));
    }
    Ok(hash)
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    // Hash diferente do esperado é erro; vazio só calcula
    #[test]
    fn hash_do_modelo() {
        let p = std::env::temp_dir().join(format!("af-modelo-{}", std::process::id()));
        std::fs::write(&p, b"abc").unwrap();
        let h = conferir_hash(&p, "").unwrap();
        assert_eq!(
            h,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert!(
            conferir_hash(&p, "00")
                .unwrap_err()
                .contains("não foi carregado")
        );
        std::fs::remove_file(p).ok();
    }

    // O hash fixo é o do release (64 dígitos hex): nunca vazio, senão qualquer arquivo passaria
    #[test]
    fn hash_fixo() {
        assert_eq!(SHA256.len(), 64);
        assert!(SHA256.chars().all(|c| c.is_ascii_hexdigit()));
    }
}
// #endregion
