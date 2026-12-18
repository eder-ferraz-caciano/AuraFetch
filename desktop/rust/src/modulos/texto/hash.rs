//! Hashes de texto (com salt opcional no fim) e de arquivo: MD5, SHA-1, SHA-256 e SHA-512.
//! O arquivo é lido aos poucos, só o que o usuário escolheu no diálogo.

use std::io::Read;
use std::path::Path;

use md5::Md5;
use sha1::Sha1;
use sha2::{Digest, Sha256, Sha512};

// #region Tipos
/// Os quatro hashes de uma entrada, em hexadecimal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hashes {
    pub md5: String,
    pub sha1: String,
    pub sha256: String,
    pub sha512: String,
}
// #endregion

// #region Cálculo
// Hashes do texto com o salt colado no fim
pub fn de_texto(texto: &str, salt: &str) -> Hashes {
    let mut calculo = Calculo::default();
    calculo.somar(texto.as_bytes());
    calculo.somar(salt.as_bytes());
    calculo.terminar()
}

// Hashes de um arquivo, lido em blocos de 64 KB
pub fn de_arquivo(caminho: &Path) -> Result<Hashes, String> {
    let mut arquivo =
        std::fs::File::open(caminho).map_err(|e| format!("Não abri {}: {e}", caminho.display()))?;
    let mut calculo = Calculo::default();
    let mut buffer = vec![0u8; 64 * 1024];
    loop {
        let lidos = arquivo
            .read(&mut buffer)
            .map_err(|e| format!("Falha ao ler: {e}"))?;
        if lidos == 0 {
            break;
        }
        calculo.somar(&buffer[..lidos]);
    }
    Ok(calculo.terminar())
}

// O texto do quadro de resultado
pub fn descrever(hashes: &Hashes) -> String {
    format!(
        "MD5      {}\nSHA-1    {}\nSHA-256  {}\nSHA-512  {}\n",
        hashes.md5, hashes.sha1, hashes.sha256, hashes.sha512
    )
}
// #endregion

// #region Auxiliares
/// Os quatro cálculos andando juntos.
#[derive(Default)]
struct Calculo {
    md5: Md5,
    sha1: Sha1,
    sha256: Sha256,
    sha512: Sha512,
}

impl Calculo {
    // Soma um pedaço da entrada aos quatro
    fn somar(&mut self, bytes: &[u8]) {
        self.md5.update(bytes);
        self.sha1.update(bytes);
        self.sha256.update(bytes);
        self.sha512.update(bytes);
    }

    // Fecha os quatro em hexadecimal
    fn terminar(self) -> Hashes {
        Hashes {
            md5: hex(&self.md5.finalize()),
            sha1: hex(&self.sha1.finalize()),
            sha256: hex(&self.sha256.finalize()),
            sha512: hex(&self.sha512.finalize()),
        }
    }
}

// Bytes em hexadecimal minúsculo
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn valores_conhecidos() {
        let h = de_texto("ab", "c");
        assert_eq!(h.md5, "900150983cd24fb0d6963f7d28e17f72");
        assert_eq!(h.sha1, "a9993e364706816aba3e25717850c26c9cd0d89d");
        assert_eq!(
            h.sha256,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert!(h.sha512.starts_with("ddaf35a193617aba"));
    }

    #[test]
    fn arquivo_igual_ao_texto() {
        let caminho = std::env::temp_dir().join(format!("aurafetch-hash-{}", std::process::id()));
        std::fs::write(&caminho, "abc").unwrap();
        let h = de_arquivo(&caminho).unwrap();
        std::fs::remove_file(&caminho).ok();
        assert_eq!(h, de_texto("abc", ""));
    }
}
// #endregion
