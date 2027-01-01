//! Os arquivos do MCP, na pasta de dados do AuraFetch (0600): o interruptor, o registro de
//! auditoria (só acrescenta) e a fila de propostas (um arquivo por proposta, sem corrida entre o
//! processo do MCP e o da tela).

use serde::{Deserialize, Serialize};
use std::io::Write;
use std::path::PathBuf;

use super::redigir;

// #region Caminhos
// Um nome dentro da pasta de dados
fn caminho(nome: &str) -> Result<PathBuf, String> {
    Ok(crate::modulos::http::armazenamento::pasta_dados()?.join(nome))
}

// O registro de auditoria
pub fn arquivo_auditoria() -> Result<PathBuf, String> {
    caminho("mcp-auditoria.log")
}

// A pasta da fila de propostas
pub fn pasta_propostas() -> Result<PathBuf, String> {
    caminho("mcp-propostas")
}

// O_NOFOLLOW (Linux): abrir um link simbólico falha
#[cfg(unix)]
const NOFOLLOW: i32 = 0o400000;

// Só para o dono e sem seguir link. No Windows, a pasta do perfil já é só do usuário (herda a ACL)
fn so_do_dono(opcoes: &mut std::fs::OpenOptions) -> &mut std::fs::OpenOptions {
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opcoes.mode(0o600).custom_flags(NOFOLLOW);
    }
    opcoes
}

// Sem O_NOFOLLOW no Windows: recusa o link antes de abrir
fn recusar_link(caminho: &std::path::Path) -> Result<(), String> {
    if std::fs::symlink_metadata(caminho).is_ok_and(|m| m.file_type().is_symlink()) {
        return Err("O arquivo do MCP é um link simbólico: recusado.".into());
    }
    Ok(())
}

// Grava um arquivo novo 0600 (sem seguir link) por cima, pelo .tmp + rename
fn gravar_privado(destino: &std::path::Path, conteudo: &[u8]) -> Result<(), String> {
    if let Some(p) = destino.parent() {
        std::fs::create_dir_all(p).map_err(|e| format!("Não deu para criar {}: {e}", p.display()))?;
    }
    // Um temporário por gravação: duas propostas iguais ao mesmo tempo não brigam pelo nome
    static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.subsec_nanos());
    let tmp = destino.with_extension(format!("{}-{n}-{nanos}.tmp", std::process::id()));
    let mut f = so_do_dono(std::fs::OpenOptions::new().write(true).create_new(true))
        .open(&tmp)
        .map_err(|e| format!("Não deu para gravar o arquivo do MCP ({}).", e.kind()))?;
    let r = f.write_all(conteudo).and_then(|_| f.sync_all()).and_then(|_| std::fs::rename(&tmp, destino));
    if let Err(e) = r {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("Não deu para gravar o arquivo do MCP ({}).", e.kind()));
    }
    Ok(())
}
// #endregion

// #region Ligado / desligado
#[derive(Debug, Default, Serialize, Deserialize)]
struct Preferencia {
    ligado: bool,
}

// O MCP está liberado pelo usuário? (arquivo ausente, ilegível ou link: desligado)
pub fn ligado() -> bool {
    let Ok(c) = caminho("mcp.json") else { return false };
    if std::fs::symlink_metadata(&c).is_ok_and(|m| m.file_type().is_symlink()) {
        return false;
    }
    // Só exatamente {"ligado":true} (sem espaços): chave repetida, outro campo ou outra forma vale desligado
    std::fs::read_to_string(c)
        .ok()
        .is_some_and(|t| t.chars().filter(|c| !c.is_ascii_whitespace()).collect::<String>() == r#"{"ligado":true}"#)
}

// Liga ou desliga (só a tela chama; nenhuma ferramenta do MCP mexe nisto)
pub fn definir_ligado(ligado: bool) -> Result<(), String> {
    let texto = serde_json::to_vec(&Preferencia { ligado }).map_err(|e| e.to_string())?;
    gravar_privado(&caminho("mcp.json")?, &texto)
}
// #endregion

// #region Auditoria
/// Uma linha do registro de auditoria.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Entrada {
    pub quando: String,
    pub quem: String,
    pub ferramenta: String,
    pub argumentos: String,
    pub resultado: String,
}

// Acrescenta uma linha (O_APPEND, 0600, segredos ocultos); o arquivo nunca é reescrito por aqui
pub fn auditar(quem: &str, ferramenta: &str, argumentos: &str, resultado: &str) -> Result<(), String> {
    let caminho = arquivo_auditoria()?;
    if let Some(p) = caminho.parent() {
        std::fs::create_dir_all(p).map_err(|e| format!("Não deu para criar a pasta do registro ({}).", e.kind()))?;
    }
    let limpo = |t: &str, n: usize| redigir::cortar(&redigir::ocultar(t), n);
    let entrada = Entrada {
        quando: chrono::Local::now().format("%d/%m/%Y %H:%M:%S").to_string(),
        quem: limpo(quem, 20),
        ferramenta: limpo(ferramenta, 60),
        argumentos: limpo(argumentos, 1500),
        resultado: limpo(resultado, 200),
    };
    let mut linha = serde_json::to_string(&entrada).map_err(|e| e.to_string())?;
    linha.push('\n');
    recusar_link(&caminho)?;
    let mut f = so_do_dono(std::fs::OpenOptions::new().append(true).create(true))
        .open(&caminho)
        .map_err(|e| format!("Não deu para abrir o registro de auditoria ({}).", e.kind()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = f.set_permissions(std::fs::Permissions::from_mode(0o600));
    }
    f.write_all(linha.as_bytes())
        .map_err(|e| format!("Não deu para gravar no registro de auditoria ({}).", e.kind()))
}

// As últimas linhas do registro (para a tela; a mais nova primeiro)
pub fn ultimas(n: usize) -> Vec<Entrada> {
    let texto = arquivo_auditoria().ok().and_then(|c| std::fs::read_to_string(c).ok()).unwrap_or_default();
    let mut v: Vec<Entrada> = texto.lines().filter_map(|l| serde_json::from_str(l).ok()).collect();
    v.reverse();
    v.truncate(n);
    v
}
// #endregion

// #region Propostas
/// Quantas propostas podem esperar ao mesmo tempo (um assistente não inunda a fila).
pub const MAX_PROPOSTAS: usize = 20;
/// O maior arquivo de proposta que a tela lê.
const MAX_BYTES: u64 = 8 * 1024;

/// Um pedido de envio feito pelo assistente, à espera do usuário. Só o id da requisição vale:
/// a tela busca a requisição na coleção dela e mostra o que ELA vai enviar.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Proposta {
    pub requisicao_id: String,
    /// O motivo escrito pelo assistente: dado não confiável, mostrado como citação.
    pub motivo: String,
}

/// Uma proposta lida da pasta (o id é o nome do arquivo).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lida {
    pub id: String,
    pub proposta: Option<Proposta>,
    /// Por que não deu para ler (proposta inválida: só pode ser recusada).
    pub defeito: Option<String>,
}

// O nome do arquivo: sha256 da requisição (a mesma proposta vira um arquivo só)
pub fn id_de(requisicao_id: &str) -> String {
    use sha2::Digest;
    sha2::Sha256::digest(requisicao_id.as_bytes())
        .iter()
        .take(16)
        .map(|b| format!("{b:02x}"))
        .collect()
}

// O que a fila trava: a própria pasta; no Windows, que não trava pasta, um arquivo dentro dela
fn abrir_trava(pasta: &std::path::Path) -> std::io::Result<std::fs::File> {
    #[cfg(not(windows))]
    return std::fs::File::open(pasta);
    #[cfg(windows)]
    {
        let arquivo = pasta.join(".trava");
        if std::fs::symlink_metadata(&arquivo).is_ok_and(|m| m.file_type().is_symlink()) {
            return Err(std::io::ErrorKind::PermissionDenied.into());
        }
        std::fs::OpenOptions::new().write(true).create(true).truncate(false).open(arquivo)
    }
}

// Grava a proposta (pasta 0700, arquivo 0600)
pub fn propor(p: &Proposta) -> Result<String, String> {
    let pasta = pasta_propostas()?;
    // A fila não pode ser um link (gravaria noutro lugar)
    if std::fs::symlink_metadata(&pasta).is_ok_and(|m| !m.is_dir() || m.file_type().is_symlink()) {
        return Err("A pasta da fila de propostas não é uma pasta comum: recusado.".into());
    }
    std::fs::create_dir_all(&pasta).map_err(|e| format!("Não deu para criar a fila ({}).", e.kind()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&pasta, std::fs::Permissions::from_mode(0o700));
    }
    // Trava a fila (flock): o limite vale também com chamadas ao mesmo tempo
    let trava = abrir_trava(&pasta).map_err(|e| format!("Não deu para abrir a fila ({:?}).", e.kind()))?;
    // Solta ao fechar (no fim da função)
    trava.lock().map_err(|_| "Não deu para travar a fila.".to_string())?;
    let id = id_de(&p.requisicao_id);
    let destino = pasta.join(format!("{id}.json"));
    if !destino.exists() && listar().len() >= MAX_PROPOSTAS {
        return Err(format!("Já há {MAX_PROPOSTAS} propostas esperando o usuário: espere ele responder."));
    }
    gravar_privado(&destino, &serde_json::to_vec(p).map_err(|e| e.to_string())?)?;
    Ok(id)
}

// Todas as propostas da pasta (as mais antigas primeiro); nada ocupa a fila sem aparecer
pub fn listar() -> Vec<Lida> {
    let Ok(pasta) = pasta_propostas() else { return Vec::new() };
    let Ok(entradas) = std::fs::read_dir(&pasta) else { return Vec::new() };
    let mut v: Vec<(std::time::SystemTime, Lida)> = Vec::new();
    for e in entradas.flatten() {
        let nome = e.file_name().to_string_lossy().to_string();
        let Some(id) = nome.strip_suffix(".json") else { continue };
        let meta = std::fs::symlink_metadata(e.path());
        let quando = meta.as_ref().ok().and_then(|m| m.modified().ok()).unwrap_or(std::time::UNIX_EPOCH);
        let defeito = match &meta {
            Err(_) => Some("não deu para ler".to_string()),
            Ok(m) if m.file_type().is_symlink() => Some("é um link simbólico".to_string()),
            Ok(m) if m.len() > MAX_BYTES => Some("arquivo grande demais".to_string()),
            _ => None,
        };
        let lida = match defeito {
            Some(d) => Lida { id: redigir::cortar(id, 40), proposta: None, defeito: Some(d) },
            None => match std::fs::read_to_string(e.path()).ok().and_then(|t| serde_json::from_str::<Proposta>(&t).ok()) {
                Some(mut p) if id_de(&p.requisicao_id) == id => {
                    p.motivo = redigir::cortar(&redigir::ocultar(&p.motivo), 500);
                    Lida { id: id.to_string(), proposta: Some(p), defeito: None }
                }
                Some(_) => Lida { id: id.to_string(), proposta: None, defeito: Some("o conteúdo não confere com o nome (trocado por fora)".into()) },
                None => Lida { id: redigir::cortar(id, 40), proposta: None, defeito: Some("JSON inválido".into()) },
            },
        };
        v.push((quando, lida));
    }
    v.sort_by_key(|(q, _)| *q);
    v.into_iter().map(|(_, l)| l).collect()
}

// Tira a proposta da fila (a tela chama ao enviar ou recusar)
pub fn retirar(id: &str) {
    if id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        && let Ok(p) = pasta_propostas()
    {
        let _ = std::fs::remove_file(p.join(format!("{id}.json")));
    }
}
// #endregion
