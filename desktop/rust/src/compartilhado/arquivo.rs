//! Arquivos do usuário (importar, exportar, corpo binário): erros em português, com o nome
//! do arquivo, e a gravação privada (0600) para o que pode ter tokens e senhas.

use std::io::ErrorKind;
use std::path::Path;

// #region Erros
// O erro de E/S em português (o sistema devolve "No such file or directory" e afins)
pub fn erro(e: &std::io::Error) -> String {
    match e.kind() {
        ErrorKind::NotFound => "o arquivo não existe".into(),
        ErrorKind::PermissionDenied => "sem permissão para acessar o arquivo".into(),
        ErrorKind::IsADirectory => "é uma pasta, não um arquivo".into(),
        ErrorKind::NotADirectory => "uma parte do caminho não é uma pasta".into(),
        ErrorKind::StorageFull => "o disco está cheio".into(),
        ErrorKind::ReadOnlyFilesystem => "o disco é só de leitura".into(),
        ErrorKind::InvalidData => "o conteúdo não é texto UTF-8".into(),
        ErrorKind::InvalidFilename => "o nome do arquivo é inválido ou longo demais".into(),
        ErrorKind::FileTooLarge => "o arquivo é grande demais".into(),
        ErrorKind::QuotaExceeded => "a cota de disco acabou".into(),
        ErrorKind::ResourceBusy => "o arquivo está em uso".into(),
        ErrorKind::Interrupted | ErrorKind::TimedOut => {
            "a operação foi interrompida; tente de novo".into()
        }
        ErrorKind::OutOfMemory => "faltou memória".into(),
        // "file name contained an unexpected NUL byte" e afins
        ErrorKind::InvalidInput => "o caminho tem um caractere inválido".into(),
        // Nada em inglês: o resto diz o código do sistema
        _ => match e.raw_os_error() {
            Some(40) => "há um laço de links no caminho".into(),
            Some(18) => "não dá para mover entre discos".into(),
            Some(n) => format!("falha de leitura/gravação (erro {n} do sistema)"),
            None => "falha de leitura/gravação".into(),
        },
    }
}

// O erro ao gravar em português, dizendo se a culpa é da pasta (inexistente ou sem permissão)
pub fn erro_gravacao(e: &std::io::Error, caminho: &str) -> String {
    let pasta = Path::new(caminho)
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let nome = super::texto::caminho(&pasta.to_string_lossy());
    match e.kind() {
        ErrorKind::NotFound if !pasta.is_dir() => format!("a pasta \"{nome}\" não existe"),
        ErrorKind::NotFound | ErrorKind::PermissionDenied | ErrorKind::ReadOnlyFilesystem => {
            if pasta.is_dir() && e.kind() != ErrorKind::ReadOnlyFilesystem {
                format!("sem permissão para gravar na pasta \"{nome}\"")
            } else {
                format!("não dá para gravar na pasta \"{nome}\" (só leitura)")
            }
        }
        _ => erro(e),
    }
}

// O nome para as mensagens: o nome dado, senão o do caminho, senão "(sem nome)"
pub fn nome_para_mensagem(nome: &str, caminho: &str) -> String {
    let nome = if nome.trim().is_empty() {
        Path::new(caminho)
            .file_name()
            .map_or(String::new(), |n| n.to_string_lossy().into_owned())
    } else {
        nome.to_string()
    };
    if nome.trim().is_empty() {
        "(sem nome)".into()
    } else {
        super::texto::valor(&nome)
    }
}

// O nome do arquivo, sem a pasta. A barra invertida só separa no Windows ou num caminho do
// Windows (C:\..., \\servidor\...): no Linux ela pode fazer parte do nome
pub fn nome_do_arquivo(caminho: &str) -> &str {
    let b = caminho.as_bytes();
    let do_windows = cfg!(windows)
        || caminho.starts_with("\\\\")
        || (b.len() > 2 && b[0].is_ascii_alphabetic() && b[1] == b':' && b[2] == b'\\');
    caminho
        .rsplit(|c| c == '/' || (do_windows && c == '\\'))
        .next()
        .unwrap_or(caminho)
}

// Abre o arquivo no programa padrão, sem shell (o caminho vai como argumento separado)
pub fn abrir_no_sistema(caminho: &std::path::Path) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    let mut comando = {
        let mut c = std::process::Command::new("explorer");
        c.arg(caminho);
        c
    };
    #[cfg(target_os = "macos")]
    let mut comando = {
        let mut c = std::process::Command::new("open");
        c.arg(caminho);
        c
    };
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let mut comando = {
        let mut c = std::process::Command::new("xdg-open");
        c.arg(caminho);
        c
    };
    comando
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Não achou um programa para abrir: {e}"))
}

// Confere que o caminho é um arquivo existente (pasta e inexistente dão erro claro)
pub fn conferir_arquivo(caminho: &str) -> Result<std::fs::Metadata, String> {
    if caminho.trim().is_empty() {
        return Err("nenhum arquivo escolhido".into());
    }
    let meta = std::fs::metadata(caminho).map_err(|e| erro(&e))?;
    if meta.is_dir() {
        return Err("é uma pasta, não um arquivo".into());
    }
    Ok(meta)
}
// #endregion

// #region Gravação
// Grava só para o dono (0600), inclusive ao substituir um arquivo que já existia
pub fn gravar_privado(caminho: &str, conteudo: &[u8]) -> Result<(), String> {
    use std::io::Write;
    if Path::new(caminho).is_dir() {
        return Err("é uma pasta, não um arquivo".into());
    }
    let mut opcoes = std::fs::OpenOptions::new();
    opcoes.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
        opcoes.mode(0o600);
        let mut arquivo = opcoes
            .open(caminho)
            .map_err(|e| erro_gravacao(&e, caminho))?;
        std::fs::set_permissions(caminho, std::fs::Permissions::from_mode(0o600))
            .map_err(|e| erro(&e))?;
        return arquivo.write_all(conteudo).map_err(|e| erro(&e));
    }
    #[cfg(not(unix))]
    {
        let mut arquivo = opcoes
            .open(caminho)
            .map_err(|e| erro_gravacao(&e, caminho))?;
        arquivo.write_all(conteudo).map_err(|e| erro(&e))
    }
}
// #endregion

#[cfg(test)]
mod testes {
    use super::*;

    // O caminho do Windows nunca vira nome (revelaria o usuário e as pastas ao servidor)
    #[test]
    fn nome_sem_a_pasta() {
        assert_eq!(nome_do_arquivo("C:\\Users\\ana\\foto.png"), "foto.png");
        assert_eq!(nome_do_arquivo("C:/Users/ana/foto.png"), "foto.png");
        assert_eq!(nome_do_arquivo("\\\\servidor\\pasta\\a b.pdf"), "a b.pdf");
        assert_eq!(nome_do_arquivo("/tmp/a b/c.txt"), "c.txt");
        assert_eq!(nome_do_arquivo("c.txt"), "c.txt");
        #[cfg(unix)]
        assert_eq!(nome_do_arquivo("/tmp/a\\b.txt"), "a\\b.txt");
    }

    #[test]
    fn erros_de_gravacao_dizem_a_pasta() {
        let base = std::env::temp_dir().join(format!("af-grav-{}", std::process::id()));
        let inexistente = base.join("naoexiste/x.json");
        let e = gravar_privado(&inexistente.to_string_lossy(), b"{}").unwrap_err();
        assert!(
            e.starts_with("a pasta \"") && e.ends_with("naoexiste\" não existe"),
            "{e}"
        );
        let e = gravar_privado("/proc/x.json", b"{}").unwrap_err();
        assert!(
            e.contains("/proc") && !e.contains("arquivo não existe"),
            "{e}"
        );
        #[cfg(unix)]
        if !std::path::Path::new("/root")
            .metadata()
            .is_ok_and(|m| m.permissions().readonly())
        {
            let e = gravar_privado("/root/af-x.json", b"{}");
            if let Err(e) = e {
                assert!(
                    e.contains("sem permissão para gravar na pasta \"/root\""),
                    "{e}"
                );
            }
        }
        // Nenhuma mensagem sai em inglês
        let e = erro(&std::io::Error::from_raw_os_error(36));
        assert!(!e.contains("too long") && !e.is_empty(), "{e}");
        let e = erro(&std::io::Error::other("boom"));
        assert_eq!(e, "falha de leitura/gravação");
    }

    #[test]
    fn mensagens_e_permissao() {
        let pasta = std::env::temp_dir().join(format!("aurafetch-arquivo-{}", std::process::id()));
        std::fs::create_dir_all(&pasta).unwrap();
        let p = pasta.to_string_lossy().to_string();
        assert_eq!(
            conferir_arquivo(&p).unwrap_err(),
            "é uma pasta, não um arquivo"
        );
        assert_eq!(
            conferir_arquivo(&format!("{p}/nada")).unwrap_err(),
            "o arquivo não existe"
        );
        assert_eq!(
            gravar_privado(&p, b"x").unwrap_err(),
            "é uma pasta, não um arquivo"
        );
        let f = format!("{p}/x.json");
        std::fs::write(&f, "velho").unwrap();
        gravar_privado(&f, b"novo").unwrap();
        assert_eq!(std::fs::read_to_string(&f).unwrap(), "novo");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                std::fs::metadata(&f).unwrap().permissions().mode() & 0o777,
                0o600
            );
        }
        assert!(nome_para_mensagem("", "/a/b.bin").contains("b.bin"));
        assert_eq!(nome_para_mensagem("", ""), "(sem nome)");
        std::fs::remove_dir_all(&pasta).ok();
    }
}
