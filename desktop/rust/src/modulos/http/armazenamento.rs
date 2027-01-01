//! Onde a coleção fica: `$XDG_DATA_HOME/aurafetch/workspace.json` (ou `~/.local/share/…`; no
//! Windows, `%APPDATA%\aurafetch`),
//! só para o usuário (0600), gravado por inteiro de uma vez (arquivo temporário + rename).

use std::io::Write;
use std::path::{Path, PathBuf};

use super::modelo::{Banco, novo_workspace};

// #region Caminho
/// A pasta trocada pelos testes (nunca a do usuário).
static PASTA_FIXA: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

// Fixa a pasta de dados deste processo (os testes usam uma pasta temporária)
pub fn usar_pasta(pasta: PathBuf) {
    let _ = PASTA_FIXA.set(pasta);
}

// A pasta de dados do app (AURAFETCH_DADOS troca, para QA). Sem HOME nem XDG_DATA_HOME
// é erro: a pasta temporária perderia a coleção no próximo boot sem ninguém saber
pub fn pasta_dados() -> Result<PathBuf, String> {
    if let Some(pasta) = PASTA_FIXA.get() {
        return Ok(pasta.clone());
    }
    let var = |nome: &str| std::env::var_os(nome).filter(|v| !v.is_empty());
    // No Windows, %APPDATA%\aurafetch (o %LOCALAPPDATA%\aurafetch é onde o app antigo se instala)
    #[cfg(windows)]
    return escolher_pasta(var("AURAFETCH_DADOS"), var("APPDATA"), None);
    #[cfg(not(windows))]
    escolher_pasta(var("AURAFETCH_DADOS"), var("XDG_DATA_HOME"), var("HOME"))
}

// A regra da pasta de dados, separada das variáveis de ambiente (para testar)
fn escolher_pasta(
    dados: Option<std::ffi::OsString>,
    xdg: Option<std::ffi::OsString>,
    home: Option<std::ffi::OsString>,
) -> Result<PathBuf, String> {
    if let Some(pasta) = dados {
        return Ok(PathBuf::from(pasta));
    }
    xdg.map(PathBuf::from)
        .or_else(|| home.map(|h| PathBuf::from(h).join(".local/share")))
        .map(|base| base.join("aurafetch"))
        .ok_or_else(|| {
            if cfg!(windows) {
                "Não sei onde gravar a coleção: APPDATA está vazio (defina-o, ou AURAFETCH_DADOS).".into()
            } else {
                "Não sei onde gravar a coleção: HOME e XDG_DATA_HOME estão vazios (defina um deles, ou AURAFETCH_DADOS).".into()
            }
        })
}

// O arquivo da coleção
pub fn arquivo_padrao() -> Result<PathBuf, String> {
    Ok(pasta_dados()?.join("workspace.json"))
}
// #endregion

// #region Leitura e escrita
// Lê a coleção; sem arquivo, começa com um workspace de exemplo
pub fn carregar(arquivo: &Path) -> Result<Banco, String> {
    esperar_gravacoes();
    match std::fs::read_to_string(arquivo) {
        Ok(texto) => ler_texto(&texto),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Banco {
            collection: vec![novo_workspace("Meu workspace")],
            globals: Vec::new(),
        }),
        Err(e) => Err(format!(
            "Não consegui ler {}: {}",
            arquivo.display(),
            crate::compartilhado::rede::erro_pt(&e.to_string())
        )),
    }
}

// Lê o JSON da coleção (o arquivo do app ou o "Exportar" do React)
pub fn ler_texto(texto: &str) -> Result<Banco, String> {
    // O React também aceitava só a lista de nós
    if texto.trim_start().starts_with('[') {
        return serde_json::from_str(texto)
            .map(|collection| Banco {
                collection,
                globals: Vec::new(),
            })
            .map_err(|e| erro_json(&e));
    }
    serde_json::from_str(texto).map_err(|e| erro_json(&e))
}

// #region Gravação em segundo plano
// Quantas gravações estão na fila ou em andamento, e a última geração já gravada
static FILA: std::sync::Mutex<(usize, u64)> = std::sync::Mutex::new((0, 0));
static LIVRE: std::sync::Condvar = std::sync::Condvar::new();
static GERACAO: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

// Grava noutra thread (o disco lento não trava a tela); a mais nova vence e a antiga que
// chegar depois não grava por cima. `fim` recebe o erro, se houver.
pub fn gravar_em_segundo_plano(
    arquivo: PathBuf,
    banco: Banco,
    fim: impl FnOnce(Result<(), String>) + Send + 'static,
) {
    let geracao = GERACAO.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
    if let Ok(mut fila) = FILA.lock() {
        fila.0 += 1;
    }
    std::thread::spawn(move || {
        static UMA_POR_VEZ: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let resultado = {
            let _vez = UMA_POR_VEZ.lock();
            // Só a mais nova grava: com o disco lento, as antigas na fila não somam escritas
            let ja_gravada = FILA.lock().map(|f| f.1).unwrap_or(0);
            let mais_nova = GERACAO.load(std::sync::atomic::Ordering::SeqCst);
            if geracao < ja_gravada || geracao < mais_nova {
                Ok(())
            } else {
                let r = gravar(&arquivo, &banco);
                if let Ok(mut fila) = FILA.lock() {
                    fila.1 = fila.1.max(geracao);
                }
                r
            }
        };
        if let Ok(mut fila) = FILA.lock() {
            fila.0 -= 1;
        }
        LIVRE.notify_all();
        fim(resultado);
    });
}

// Espera as gravações pendentes (no máximo 30 s): ler, exportar e fechar veem o que foi gravado
pub fn esperar_gravacoes() {
    // Com o disco muito lento, espera mais: sair antes deixaria só o .tmp
    esperar_gravacoes_ate(std::time::Duration::from_secs(180));
}

// Espera as gravações pendentes até o prazo (o fim da sessão do Windows dá só uns 5 s)
pub fn esperar_gravacoes_ate(prazo: std::time::Duration) {
    let Ok(fila) = FILA.lock() else { return };
    let _ = LIVRE.wait_timeout_while(fila, prazo, |f| f.0 > 0);
}
// #endregion

// Grava a coleção inteira, sem deixar o arquivo pela metade se algo falhar
pub fn gravar(arquivo: &Path, banco: &Banco) -> Result<(), String> {
    let texto = serde_json::to_string_pretty(banco).map_err(|e| e.to_string())?;
    let pasta = arquivo.parent().unwrap_or(Path::new("."));
    std::fs::create_dir_all(pasta).map_err(|e| erro_io(pasta, &e))?;
    let temporario = arquivo.with_extension("json.tmp");
    {
        let mut opcoes = std::fs::OpenOptions::new();
        opcoes.write(true).create(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opcoes.mode(0o600);
        }
        let mut saida = opcoes
            .open(&temporario)
            .map_err(|e| erro_io(&temporario, &e))?;
        saida
            .write_all(texto.as_bytes())
            .and_then(|_| saida.sync_all())
            .map_err(|e| erro_io(&temporario, &e))?;
    }
    std::fs::rename(&temporario, arquivo).map_err(|e| erro_io(arquivo, &e))
}
// #endregion

// #region Auxiliares
// Erro de arquivo em português
fn erro_io(caminho: &Path, erro: &std::io::Error) -> String {
    format!(
        "Não consegui gravar {}: {}",
        caminho.display(),
        crate::compartilhado::rede::erro_pt(&erro.to_string())
    )
}

// Erro de JSON em português, com linha e coluna
fn erro_json(erro: &serde_json::Error) -> String {
    format!(
        "O arquivo não é uma coleção do AuraFetch (JSON inválido na linha {}, coluna {}).",
        erro.line(),
        erro.column().max(1)
    )
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    // Sem HOME nem XDG_DATA_HOME é erro, nunca a pasta temporária (B5)
    #[test]
    fn sem_home_e_erro_explicito() {
        let erro = escolher_pasta(None, None, None).unwrap_err();
        assert!(erro.contains(if cfg!(windows) { "APPDATA" } else { "HOME" }), "{erro}");
        assert_eq!(
            escolher_pasta(None, None, Some("/home/x".into())).unwrap(),
            PathBuf::from("/home/x/.local/share/aurafetch")
        );
        assert_eq!(
            escolher_pasta(Some("/d".into()), None, None).unwrap(),
            PathBuf::from("/d")
        );
    }

    #[test]
    fn grava_le_e_comeca_com_exemplo() {
        let pasta = std::env::temp_dir().join(format!("aurafetch-teste-{}", std::process::id()));
        let arquivo = pasta.join("workspace.json");
        let banco = carregar(&arquivo).unwrap();
        assert_eq!(banco.collection[0].tipo, "workspace");
        gravar(&arquivo, &banco).unwrap();
        assert_eq!(carregar(&arquivo).unwrap(), banco);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let modo = std::fs::metadata(&arquivo).unwrap().permissions().mode();
            assert_eq!(modo & 0o777, 0o600);
        }
        std::fs::remove_dir_all(pasta).ok();
    }

    #[test]
    fn json_invalido_em_portugues() {
        let erro = ler_texto("{ nada").unwrap_err();
        assert!(erro.contains("linha 1"));
        assert_eq!(ler_texto("[]").unwrap().collection.len(), 0);
    }
}
// #endregion
