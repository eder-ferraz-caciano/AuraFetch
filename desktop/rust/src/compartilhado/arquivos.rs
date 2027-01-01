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
            crate::compartilhado::texto::valor(&caminho.display().to_string())
        )),
        Err(e) => {
            let motivo = match e.kind() {
                std::io::ErrorKind::NotFound => "a pasta não existe".to_string(),
                std::io::ErrorKind::PermissionDenied => "sem permissão".to_string(),
                // Nada em inglês ("File name too long", "unexpected NUL byte")
                _ => crate::compartilhado::arquivo::erro(&e),
            };
            Err(format!(
                "Não abri {}: {motivo}.",
                crate::compartilhado::texto::valor(&caminho.display().to_string())
            ))
        }
    }
}
// #endregion

// #region Varredura
// Lista os arquivos de texto da pasta, ordenados pelo caminho
pub fn listar_arquivos(raiz: &Path) -> Result<Vec<ArquivoProjeto>, String> {
    listar_arquivos_com(raiz, &Varredura::default())
}

/// O máximo de arquivos de texto numa varredura: acima disso não é a pasta de um projeto
/// (a home inteira, a raiz do disco) e a memória não aguentaria o resultado.
pub const MAX_ARQUIVOS: usize = 20_000;

/// Controle de uma varredura em segundo plano: quantos arquivos já passaram (para o progresso)
/// e o pedido de cancelar, vindos da tela.
#[derive(Clone, Default)]
pub struct Varredura {
    pub vistos: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    pub cancelar: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

impl Varredura {
    // Quantos arquivos a varredura já viu
    pub fn vistos(&self) -> usize {
        self.vistos.load(std::sync::atomic::Ordering::Relaxed)
    }

    // Pede para a varredura parar no próximo arquivo
    pub fn cancelar(&self) {
        self.cancelar
            .store(true, std::sync::atomic::Ordering::Relaxed);
    }

    // A tela pediu para parar?
    pub fn cancelada(&self) -> bool {
        self.cancelar.load(std::sync::atomic::Ordering::Relaxed)
    }
}

/// O erro de uma varredura cancelada (a tela não mostra como erro).
pub const CANCELADA: &str = "Cancelado.";

// Lista os arquivos de texto, com progresso, cancelar e o teto de MAX_ARQUIVOS
pub fn listar_arquivos_com(
    raiz: &Path,
    controle: &Varredura,
) -> Result<Vec<ArquivoProjeto>, String> {
    if !raiz.is_dir() {
        return Err(format!(
            "{} não é uma pasta",
            crate::compartilhado::texto::valor(&raiz.display().to_string())
        ));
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
    let mut sem_acesso = 0usize;
    for entrada in andador {
        if controle.cancelada() {
            return Err(CANCELADA.into());
        }
        let Ok(entrada) = entrada else {
            sem_acesso += 1;
            continue;
        };
        if !entrada.file_type().is_some_and(|t| t.is_file()) {
            continue;
        }
        controle
            .vistos
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if lista.len() >= MAX_ARQUIVOS {
            return Err(format!(
                "A pasta tem mais de {} mil arquivos de texto: escolha a pasta de um projeto, não a home ou o disco inteiro.",
                MAX_ARQUIVOS / 1000
            ));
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
    if lista.is_empty() && sem_acesso > 0 {
        return Err(format!(
            "Sem permissão para ler {} (nenhum arquivo acessível).",
            crate::compartilhado::texto::valor(&raiz.display().to_string())
        ));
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

    // Caminho longo demais ou com NUL: o erro sai em português, nunca em inglês
    #[test]
    fn erros_de_caminho_em_portugues() {
        let longo = format!("/tmp/{}", "a".repeat(5000));
        let erro = ler_pasta(&longo).unwrap_err();
        // O Windows responde "não existe" para um nome longo demais
        let esperado = if cfg!(windows) { "não existe" } else { "longo demais" };
        assert!(!erro.contains("too long") && erro.contains(esperado), "{erro}");
        let erro = ler_pasta("/tmp/a\0b").unwrap_err();
        assert!(
            !erro.contains("NUL byte") && erro.contains("caractere inválido"),
            "{erro}"
        );
    }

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

    #[test]
    fn varredura_cancelada_para() {
        let controle = Varredura::default();
        controle.cancelar();
        let erro = listar_arquivos_com(&std::env::temp_dir(), &controle).unwrap_err();
        assert_eq!(erro, CANCELADA);
    }
}
// #endregion
