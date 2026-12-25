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
        format!("{}://{}@{}:{}/{}", self.tipo.chave(), self.usuario, self.host, self.porta_efetiva(), self.banco)
    }

    // O nome curto para a lista e o título ("manejo @ 127.0.0.1:5442")
    pub fn rotulo(&self) -> String {
        if self.tipo == TipoBanco::Sqlite {
            return format!("SQLite — {}", self.banco);
        }
        format!("{} — {}@{}:{}/{}", self.tipo.rotulo(), self.usuario, self.host, self.porta_efetiva(), self.banco)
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
            db.execute(sql, &[]).map_err(|e| format!("não foi possível abrir a sessão só leitura: {e}"))?;
        }
        Ok(db)
    }
}

// A mensagem do driver em português, sem a senha
fn traduzir_erro(erro: &str) -> String {
    let minusculo = erro.to_lowercase();
    if minusculo.contains("password") || minusculo.contains("authentication") || minusculo.contains("login failed") || minusculo.contains("access denied") {
        "o banco recusou o usuário ou a senha.".into()
    } else if minusculo.contains("refused") || minusculo.contains("timed out") || minusculo.contains("timeout") {
        format!("não foi possível chegar ao banco (o servidor está no ar e a porta está certa?): {erro}")
    } else {
        format!("falha ao conectar: {erro}")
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
