//! A conexão com o banco: o tipo, o endereço e o usuário (salvos nas preferências) e a senha
//! no chaveiro do sistema, nunca em texto. Só leitura: a sessão é aberta em modo READ ONLY
//! onde o banco permite, e o programa só faz SELECT no catálogo.

use std::sync::Arc;
use std::time::Duration;

use aylis::db::{Db, DbPool};
use aylis::core::providers::{DatabaseProvider, DbDriver, DbSettings, DbTls};
use keyring::Entry;
use serde::{Deserialize, Serialize};

// #region Tipos
/// O banco de dados suportado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TipoBanco {
    #[default]
    Postgres,
    Mysql,
    Sqlserver,
    Sqlite,
}

/// Uma conexão salva: tudo menos a senha.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Conexao {
    pub tipo: TipoBanco,
    pub host: String,
    /// 0: a porta padrão do banco.
    pub porta: u16,
    /// O nome do banco (no SQLite, o caminho do arquivo).
    pub banco: String,
    pub usuario: String,
    /// Lembrar a senha no chaveiro do sistema.
    pub lembrar_senha: bool,
}
// #endregion

// #region Tipo do banco
impl TipoBanco {
    /// Os tipos na ordem do seletor da tela.
    pub const TODOS: [TipoBanco; 4] = [TipoBanco::Postgres, TipoBanco::Mysql, TipoBanco::Sqlserver, TipoBanco::Sqlite];

    // O nome na tela
    pub fn rotulo(self) -> &'static str {
        match self {
            TipoBanco::Postgres => "PostgreSQL",
            TipoBanco::Mysql => "MySQL / MariaDB",
            TipoBanco::Sqlserver => "SQL Server",
            TipoBanco::Sqlite => "SQLite",
        }
    }

    // O nome no arquivo do diagrama (`origem`)
    pub fn chave(self) -> &'static str {
        match self {
            TipoBanco::Postgres => "postgres",
            TipoBanco::Mysql => "mysql",
            TipoBanco::Sqlserver => "sqlserver",
            TipoBanco::Sqlite => "sqlite",
        }
    }

    // O tipo pelo nome do arquivo do diagrama (`origem`)
    pub fn de_chave(chave: &str) -> Option<TipoBanco> {
        TipoBanco::TODOS.into_iter().find(|t| t.chave() == chave)
    }

    // A porta padrão
    pub fn porta_padrao(self) -> u16 {
        match self {
            TipoBanco::Postgres => 5432,
            TipoBanco::Mysql => 3306,
            TipoBanco::Sqlserver => 1433,
            TipoBanco::Sqlite => 0,
        }
    }

    // O driver do aylis para o tipo
    fn driver(self) -> Result<Arc<dyn DbDriver>, String> {
        match self {
            TipoBanco::Postgres => aylis::db::PostgresDriver::default().driver(),
            TipoBanco::Mysql => aylis::db::MySqlDriver::default().driver(),
            TipoBanco::Sqlserver => aylis::db::SqlServerDriver::default().driver(),
            TipoBanco::Sqlite => aylis::db::SqliteDriver::default().driver(),
        }
    }
}
// #endregion

// #region Conectar
impl Conexao {
    // A chave da senha no chaveiro: `tipo://usuario@host:porta/banco` (sem a senha)
    pub fn chave(&self) -> String {
        if self.tipo == TipoBanco::Sqlite {
            return format!("sqlite://{}", self.banco);
        }
        format!("{}://{}@{}:{}/{}", self.tipo.chave(), self.usuario, self.host, self.porta_efetiva(), self.banco)
    }

    // O nome curto para a lista e o título ("manejo @ 127.0.0.1:5442")
    pub fn rotulo(&self) -> String {
        if self.tipo == TipoBanco::Sqlite {
            return format!("SQLite — {}", self.banco);
        }
        format!("{} — {}@{}:{}/{}", self.tipo.rotulo(), self.usuario, self.host, self.porta_efetiva(), self.banco)
    }

    // Só o que o tipo usa: o SQLite é só o caminho do arquivo (sem host, porta, usuário)
    pub fn normalizada(mut self) -> Conexao {
        if self.tipo == TipoBanco::Sqlite {
            self.host.clear();
            self.porta = 0;
            self.usuario.clear();
            self.lembrar_senha = false;
        }
        self
    }

    // A porta escolhida ou a padrão
    pub fn porta_efetiva(&self) -> u16 {
        if self.porta == 0 { self.tipo.porta_padrao() } else { self.porta }
    }

    // Confere os campos antes de conectar
    pub fn validar(&self) -> Result<(), String> {
        if self.banco.trim().is_empty() {
            return Err(if self.tipo == TipoBanco::Sqlite { "Escolha o arquivo do SQLite." } else { "Informe o nome do banco." }.into());
        }
        // Só leitura: um arquivo que não existe não é criado (o SQLite criaria um vazio)
        if self.tipo == TipoBanco::Sqlite {
            let caminho = std::path::Path::new(self.banco.trim());
            if !caminho.exists() {
                return Err(format!("O arquivo {} não existe.", caminho.display()));
            }
            if !caminho.is_file() {
                return Err(format!("{} não é um arquivo de banco SQLite (é uma pasta?).", caminho.display()));
            }
        }
        if self.tipo != TipoBanco::Sqlite {
            crate::compartilhado::rede::ler_host(&self.host)?;
            if self.usuario.trim().is_empty() {
                return Err("Informe o usuário.".into());
            }
        }
        Ok(())
    }

    // Abre a conexão (curta: o pool é de uma) e põe a sessão em só leitura
    pub fn conectar(&self, senha: &str) -> Result<Db, String> {
        self.validar()?;
        let alvo = DbSettings {
            host: self.host.trim().to_string(),
            port: self.porta_efetiva(),
            database: self.banco.trim().to_string(),
            user: self.usuario.trim().to_string(),
            password: senha.to_string(),
            tls: DbTls::Auto,
            connect_timeout: Duration::from_secs(8),
            statement_timeout: Duration::from_secs(60),
            application: "AuraFetch (diagrama, só leitura)".into(),
            ..DbSettings::default()
        };
        let pool = DbPool::new(
            self.tipo.driver()?,
            alvo,
            aylis::db::DbPoolSettings { name: "diagrama".into(), size: 1, ..Default::default() },
        );
        let db = pool.connect().map_err(|e| traduzir_erro(&e.to_string()))?;
        db.set_quiet(true);
        let somente_leitura = match self.tipo {
            TipoBanco::Postgres => Some("SET SESSION CHARACTERISTICS AS TRANSACTION READ ONLY"),
            TipoBanco::Mysql => Some("SET SESSION TRANSACTION READ ONLY"),
            TipoBanco::Sqlite => Some("PRAGMA query_only = ON"),
            // O SQL Server não tem sessão só leitura: o programa só manda SELECT
            TipoBanco::Sqlserver => None,
        };
        if let Some(sql) = somente_leitura {
            db.execute(sql, &[]).map_err(|e| format!("não foi possível abrir a sessão só leitura: {}.", limpar_erro(&e.to_string())))?;
        }
        Ok(db)
    }
}

// A porta digitada: vazia é a padrão; fora de 1..65535 é erro
pub fn ler_porta(texto: &str) -> Result<u16, String> {
    let texto = texto.trim();
    if texto.is_empty() {
        return Ok(0);
    }
    match texto.parse::<u32>() {
        Ok(p) if (1..=65535).contains(&p) => Ok(p as u16),
        _ => Err(format!("A porta \"{texto}\" não vale: use um número de 1 a 65535 (ou deixe vazio para a padrão).")),
    }
}

// O texto do erro do driver sem o que é interno: o nome do pool ("diagrama: "), o
// `DriverError { … }` do Rust e o "(os error N)"
pub fn limpar_erro(erro: &str) -> String {
    // O SQL que o driver anexa (" em: SELECT ...") não serve para quem usa a tela
    let erro = erro.split(" em: ").next().unwrap_or(erro);
    let mut texto = erro.trim().to_string();
    while let Some(resto) = texto.strip_prefix("diagrama:") {
        texto = resto.trim().to_string();
    }
    for envoltorio in ["DriverError {", "DriverError{", "Error {", "Io(", "Db("] {
        if let Some(i) = texto.find(envoltorio) {
            let dentro = texto[i + envoltorio.len()..].trim().trim_end_matches(['}', ')']).trim().to_string();
            texto = format!("{}{}", &texto[..i], dentro);
        }
    }
    if let Some(i) = texto.find(" (os error") {
        if let Some(fim) = texto[i..].find(')') {
            texto.replace_range(i..i + fim + 1, "");
        }
    }
    texto.replace('`', "").trim().trim_end_matches('.').to_string()
}

// Os erros conhecidos (SQLite, queda da conexão) em português; None: sem tradução
pub fn erro_conhecido(erro: &str) -> Option<&'static str> {
    let m = erro.to_lowercase();
    let pares: [(&[&str], &'static str); 6] = [
        (&["unable to open database file", "(14)"], "não foi possível abrir o arquivo do SQLite (ele existe e você pode ler?)"),
        (&["file is not a database", "(26)"], "o arquivo não é um banco SQLite (ou está corrompido)"),
        (&["database disk image is malformed", "(11)"], "o arquivo do SQLite está corrompido"),
        (&["database is locked", "(5)"], "o arquivo do SQLite está travado por outro programa; tente de novo"),
        (&["bytes remaining on stream", "connection closed", "connection reset", "broken pipe", "unexpected eof", "terminating connection", "server closed the connection"], "a conexão com o servidor caiu no meio da leitura"),
        (&["timed out", "timeout"], "o servidor demorou demais para responder"),
    ];
    pares.iter().find(|(chaves, _)| chaves.iter().any(|c| if c.starts_with('(') { m.ends_with(c) || m.contains(&format!("{c}.")) || m.contains(&format!("{c} ")) } else { m.contains(c) })).map(|(_, msg)| *msg)
}

// A mensagem do driver em português, sem a senha
fn traduzir_erro(erro: &str) -> String {
    let erro = &limpar_erro(erro);
    let minusculo = erro.to_lowercase();
    if let Some(msg) = erro_conhecido(erro).filter(|_| !minusculo.contains("refused")) {
        return format!("{msg}.");
    }
    if minusculo.contains("password") || minusculo.contains("authentication") || minusculo.contains("login failed") || minusculo.contains("access denied") {
        "o banco recusou o usuário ou a senha.".into()
    } else if minusculo.contains("refused") || minusculo.contains("timed out") || minusculo.contains("timeout") {
        format!("não foi possível chegar ao banco (o servidor está no ar e a porta está certa?). Detalhe: {erro}.")
    } else {
        format!("falha ao conectar: {erro}.")
    }
}
// #endregion

// #region Senha no chaveiro
/// O nome do serviço no chaveiro do sistema.
const SERVICO: &str = "AuraFetch Banco";

// Guarda a senha da conexão no chaveiro
pub fn guardar_senha(conexao: &Conexao, senha: &str) -> Result<(), String> {
    Entry::new(SERVICO, &conexao.chave()).and_then(|e| e.set_password(senha)).map_err(traduzir_chaveiro)
}

// A senha guardada da conexão, se houver
pub fn ler_senha(conexao: &Conexao) -> Result<Option<String>, String> {
    match Entry::new(SERVICO, &conexao.chave()).and_then(|e| e.get_password()) {
        Ok(senha) => Ok(Some(senha)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(erro) => Err(traduzir_chaveiro(erro)),
    }
}

// Apaga a senha guardada (sem erro quando não havia)
pub fn esquecer_senha(conexao: &Conexao) -> Result<(), String> {
    match Entry::new(SERVICO, &conexao.chave()).and_then(|e| e.delete_credential()) {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(erro) => Err(traduzir_chaveiro(erro)),
    }
}

// Os erros do chaveiro em português
fn traduzir_chaveiro(erro: keyring::Error) -> String {
    match erro {
        keyring::Error::PlatformFailure(_) | keyring::Error::NoStorageAccess(_) => {
            "o chaveiro do sistema não está disponível (abra o GNOME Chaves ou o KWallet); a senha não foi lembrada.".into()
        }
        outro => format!("o chaveiro recusou: {outro}"),
    }
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn mensagens_amigaveis() {
        assert_eq!(traduzir_erro("unable to open database file: /nao/existe.db (14)"), "não foi possível abrir o arquivo do SQLite (ele existe e você pode ler?).");
        assert_eq!(traduzir_erro("file is not a database (26)"), "o arquivo não é um banco SQLite (ou está corrompido).");
        assert!(erro_conhecido("bytes remaining on stream").unwrap().contains("caiu"));
        let sqlite = Conexao { tipo: TipoBanco::Sqlite, banco: "/nao/existe/novo.db".into(), ..Default::default() };
        assert!(sqlite.validar().unwrap_err().contains("não existe"));
        assert!(!std::path::Path::new("/nao/existe/novo.db").exists());
        let pasta = Conexao { tipo: TipoBanco::Sqlite, banco: std::env::temp_dir().to_string_lossy().into_owned(), ..Default::default() };
        assert!(pasta.validar().unwrap_err().contains("pasta"));
    }

    #[test]
    fn porta_validada() {
        assert_eq!(ler_porta(""), Ok(0));
        assert_eq!(ler_porta(" 5442 "), Ok(5442));
        assert!(ler_porta("abc").unwrap_err().contains("1 a 65535"));
        assert!(ler_porta("99999").is_err());
        assert!(ler_porta("0").is_err());
    }

    #[test]
    fn erro_sem_detalhe_interno() {
        let e = limpar_erro("diagrama: DriverError { Could not connect to address `127.0.0.1:3306': Connection refused (os error 111) }");
        assert_eq!(e, "Could not connect to address 127.0.0.1:3306': Connection refused");
        assert_eq!(limpar_erro("diagrama: Connection refused (os error 111)"), "Connection refused");
        assert_eq!(limpar_erro("terminating connection due to administrator command (57P01) em: SELECT 1"), "terminating connection due to administrator command (57P01)");
        let t = traduzir_erro("diagrama: Connection refused (os error 111)");
        assert!(!t.contains("diagrama:") && !t.contains("os error"), "{t}");
    }

    #[test]
    fn sqlite_so_tem_o_caminho() {
        let c = Conexao { tipo: TipoBanco::Sqlite, host: "127.0.0.1".into(), porta: 5442, banco: "/x/t.db".into(), usuario: "manejo".into(), lembrar_senha: true }.normalizada();
        assert_eq!(c, Conexao { tipo: TipoBanco::Sqlite, banco: "/x/t.db".into(), ..Default::default() });
        assert_eq!(c.chave(), "sqlite:///x/t.db");
        let pg = Conexao { tipo: TipoBanco::Postgres, host: "h".into(), porta: 1, banco: "b".into(), usuario: "u".into(), lembrar_senha: true };
        assert_eq!(pg.clone().normalizada(), pg);
        assert_eq!(TipoBanco::de_chave("sqlite"), Some(TipoBanco::Sqlite));
    }

    #[test]
    fn chave_sem_senha_e_porta_padrao() {
        let c = Conexao { tipo: TipoBanco::Postgres, host: "127.0.0.1".into(), banco: "manejo".into(), usuario: "app".into(), ..Default::default() };
        assert_eq!(c.chave(), "postgres://app@127.0.0.1:5432/manejo");
        assert_eq!(Conexao { porta: 5442, ..c.clone() }.porta_efetiva(), 5442);
    }

    #[test]
    fn valida_campos() {
        let mut c = Conexao { tipo: TipoBanco::Mysql, host: "-oProxy".into(), banco: "x".into(), usuario: "u".into(), ..Default::default() };
        assert!(c.validar().is_err());
        c.host = "db.local".into();
        assert!(c.validar().is_ok());
        c.usuario.clear();
        assert!(c.validar().is_err());
        let sqlite = Conexao { tipo: TipoBanco::Sqlite, ..Default::default() };
        assert!(sqlite.validar().is_err());
    }

    #[test]
    fn erro_sem_senha() {
        assert_eq!(traduzir_erro("password authentication failed for user x"), "o banco recusou o usuário ou a senha.");
    }
}
// #endregion
