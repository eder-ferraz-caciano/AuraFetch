//! Varredura da pasta de um projeto: respeita o `.gitignore` e deixa os binários de fora.

use std::io::Read;
use std::path::{Path, PathBuf};

// #region Tipos
/// Um arquivo de texto do projeto; `relativo` usa sempre `/`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArquivoProjeto {
    pub relativo: String,
    pub absoluto: PathBuf,
    pub bytes: u64,
}
// Lê um caminho de pasta digitado (aceita ~ e aspas) e confere que existe e é pasta
pub fn ler_pasta(texto: &str) -> Result<std::path::PathBuf, String> {
    let limpo = texto.trim().trim_matches(['"', '\'']);
    if limpo.is_empty() {
        return Err("Informe o caminho da pasta.".into());
    }
    let caminho = match limpo.strip_prefix('~') {
        Some(resto) => {
            let casa = std::env::var_os("HOME")
                .or_else(|| std::env::var_os("USERPROFILE"))
                .ok_or("Não achei a pasta do usuário para o ~.")?;
            std::path::PathBuf::from(casa).join(resto.trim_start_matches(['/', '\\']))
        }
        None => std::path::PathBuf::from(limpo),
    };
    match std::fs::metadata(&caminho) {
        Ok(m) if m.is_dir() => Ok(caminho),
        Ok(_) => Err(format!(
            "{} é um arquivo, não uma pasta.",
            caminho.display()
        )),
        Err(e) => Err(format!("Não abri {}: {e}", caminho.display())),
    }
}
// #endregion

// #region Varredura
// Lista os arquivos de texto da pasta, ordenados pelo caminho
pub fn listar_arquivos(raiz: &Path) -> Result<Vec<ArquivoProjeto>, String> {
    if !raiz.is_dir() {
        return Err(format!("{} não é uma pasta", raiz.display()));
    }
    let andador = ignore::WalkBuilder::new(raiz)
        .hidden(true)
        .git_ignore(true)
        .git_exclude(true)
        .git_global(false)
        .require_git(false)
        .follow_links(false)
        .build();
    let mut lista = Vec::new();
    for entrada in andador.flatten() {
        if !entrada.file_type().is_some_and(|t| t.is_file()) {
            continue;
        }
        let caminho = entrada.path();
        let Ok(relativo) = caminho.strip_prefix(raiz) else {
            continue;
        };
        if e_binario(caminho) {
            continue;
        }
        let bytes = entrada.metadata().map(|m| m.len()).unwrap_or(0);
        lista.push(ArquivoProjeto {
            relativo: relativo.to_string_lossy().replace('\\', "/"),
            absoluto: caminho.to_path_buf(),
            bytes,
        });
    }
    lista.sort_by(|a, b| a.relativo.cmp(&b.relativo));
    Ok(lista)
}
// #endregion

// #region Auxiliares
// Diz se o arquivo parece binário: byte nulo ou UTF-8 inválido no começo
pub fn e_binario(caminho: &Path) -> bool {
    let Ok(mut arquivo) = std::fs::File::open(caminho) else {
        return true;
    };
    let mut buffer = [0u8; 8192];
    let Ok(lidos) = arquivo.read(&mut buffer) else {
        return true;
    };
    let trecho = &buffer[..lidos];
    if trecho.contains(&0) {
        return true;
    }
    // Um caractere cortado no fim do trecho não conta como inválido
    match std::str::from_utf8(trecho) {
        Ok(_) => false,
        Err(erro) => erro.error_len().is_some(),
    }
}

// Pasta de um caminho relativo ("." para a raiz)
pub fn pasta_de(relativo: &str) -> &str {
    relativo.rsplit_once('/').map_or(".", |(pasta, _)| pasta)
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn le_caminho_digitado() {
        let pasta = std::env::temp_dir();
        assert_eq!(
            ler_pasta(&format!("  \"{}\" ", pasta.display())).unwrap(),
            pasta
        );
        assert!(ler_pasta("").is_err());
        assert!(
            ler_pasta("/nao/existe/aqui")
                .unwrap_err()
                .starts_with("Não abri")
        );
        assert!(ler_pasta("~").unwrap().is_dir());
        let arquivo = pasta.join("aurafetch-ler-pasta.txt");
        std::fs::write(&arquivo, "x").unwrap();
        assert!(
            ler_pasta(arquivo.to_str().unwrap())
                .unwrap_err()
                .contains("é um arquivo")
        );
    }
}
// #endregion
