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
        _ => super::rede::erro_pt(&e.to_string()),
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
        let mut arquivo = opcoes.open(caminho).map_err(|e| erro(&e))?;
        std::fs::set_permissions(caminho, std::fs::Permissions::from_mode(0o600))
            .map_err(|e| erro(&e))?;
        return arquivo.write_all(conteudo).map_err(|e| erro(&e));
    }
    #[cfg(not(unix))]
    {
        let mut arquivo = opcoes.open(caminho).map_err(|e| erro(&e))?;
        arquivo.write_all(conteudo).map_err(|e| erro(&e))
    }
}
// #endregion

#[cfg(test)]
mod testes {
    use super::*;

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
