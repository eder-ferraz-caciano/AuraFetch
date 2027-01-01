//! A conexão com o banco: o tipo, o endereço e o usuário (salvos nas preferências) e a senha
//! no chaveiro do sistema, nunca em texto. Só leitura: a sessão é aberta em modo READ ONLY
//! onde o banco permite, e o programa só faz SELECT no catálogo.

use std::sync::Arc;
use std::time::Duration;

use aylis::core::providers::{DatabaseProvider, DbDriver, DbSettings, DbTls};
use aylis::db::{Db, DbPool};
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
    pub const TODOS: [TipoBanco; 4] = [
        TipoBanco::Postgres,
        TipoBanco::Mysql,
        TipoBanco::Sqlserver,
        TipoBanco::Sqlite,
    ];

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
    pub fn driver(self) -> Result<Arc<dyn DbDriver>, String> {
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
        format!(
            "{}://{}@{}:{}/{}",
            self.tipo.chave(),
            self.usuario,
            self.host,
            self.porta_efetiva(),
            self.banco
        )
    }

    // O nome curto para a lista e o título ("manejo @ 127.0.0.1:5442")
    pub fn rotulo(&self) -> String {
        if self.tipo == TipoBanco::Sqlite {
            return format!("SQLite — {}", self.banco);
        }
        format!(
            "{} — {}@{}:{}/{}",
            self.tipo.rotulo(),
            self.usuario,
            self.host,
            self.porta_efetiva(),
            self.banco
        )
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
    // A mesma conexão passando por um repasse local que o Cancelar consegue fechar (só para
    // servidor na própria máquina, sem TLS; nos outros casos, None e a conexão é direta)
    /// A mensagem de erro dita com o endereço que o usuário digitou, e não o do repasse local
    /// (`127.0.0.1:41234`) por onde a conexão passou.
    pub fn sem_rele(&self, erro: &str, por: &Conexao) -> String {
        if por.porta == self.porta_efetiva() && por.host == self.host {
            return erro.to_string();
        }
        let (de, para) = (por.porta.to_string(), self.porta_efetiva().to_string());
        let host = if self.host.trim().is_empty() {
            "localhost"
        } else {
            self.host.trim()
        };
        erro.replace(&format!("{}:{de}", por.host), &format!("{host}:{para}"))
            .replace(&format!("porta {de}"), &format!("porta {para}"))
            .replace(&format!("port {de}"), &format!("port {para}"))
    }

    pub fn pelo_rele(&self) -> Option<(crate::modulos::banco::rele::Rele, Conexao)> {
        let local = DbSettings {
            host: self.host.trim().to_string(),
            ..DbSettings::default()
        }
        .real_tls()
            == DbTls::Off;
        if self.tipo == TipoBanco::Sqlite || !local || self.host.trim().starts_with('/') {
            return None;
        }
        let host =
            if self.host.trim().is_empty() || self.host.trim().eq_ignore_ascii_case("localhost") {
                "127.0.0.1"
            } else {
                self.host.trim()
            };
        let rele = crate::modulos::banco::rele::Rele::abrir(host, self.porta_efetiva()).ok()?;
        let por = Conexao {
            host: "127.0.0.1".into(),
            porta: rele.porta,
            ..self.clone()
        };
        Some((rele, por))
    }

    pub fn porta_efetiva(&self) -> u16 {
        if self.porta == 0 {
            self.tipo.porta_padrao()
        } else {
            self.porta
        }
    }

    // Confere os campos antes de conectar
    pub fn validar(&self) -> Result<(), String> {
        if self.banco.trim().is_empty() {
            return Err(if self.tipo == TipoBanco::Sqlite {
                "Escolha o arquivo do SQLite."
            } else {
                "Informe o nome do banco."
            }
            .into());
        }
        // Só leitura: um arquivo que não existe não é criado (o SQLite criaria um vazio)
        if self.tipo == TipoBanco::Sqlite {
            let caminho = std::path::Path::new(self.banco.trim());
            if !caminho.exists() {
                return Err(format!("O arquivo {} não existe.", caminho.display()));
            }
            if !caminho.is_file() {
                return Err(format!(
                    "{} não é um arquivo de banco SQLite (é uma pasta?).",
                    caminho.display()
                ));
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
        if self.tipo == TipoBanco::Mysql && !self.host.trim().starts_with('/') {
            saudacao_mysql(self.host.trim(), self.porta_efetiva())?;
        }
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
            aylis::db::DbPoolSettings {
                name: "diagrama".into(),
                size: 1,
                ..Default::default()
            },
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
            db.execute(sql, &[]).map_err(|e| {
                format!(
                    "Não foi possível abrir a sessão só leitura: {}.",
                    limpar_erro(&e.to_string())
                )
            })?;
        }
        Ok(db)
    }
}

// O número da sessão no servidor (para encerrá-la se a leitura for abandonada)
pub fn id_da_sessao(db: &Db, tipo: TipoBanco) -> Option<i64> {
    let sql = match tipo {
        TipoBanco::Postgres => "SELECT pg_backend_pid()::bigint AS id",
        TipoBanco::Mysql => "SELECT CONNECTION_ID() AS id",
        TipoBanco::Sqlserver => "SELECT CAST(@@SPID AS bigint) AS id",
        TipoBanco::Sqlite => return None,
    };
    let linhas = db.query(sql, &[]).ok()?;
    let valor = linhas.first()?.values().first()?.clone();
    <i64 as aylis::db::FromDb>::from_db(&valor)
}

// Encerra no servidor a sessão de uma leitura abandonada (Cancelar ou limite), por uma
// conexão de controle curta: sem isso, a sessão e o socket ficam abertos lá
pub fn encerrar_sessao(conexao: &Conexao, senha: &str, id: i64) -> Result<(), String> {
    let sql = match conexao.tipo {
        TipoBanco::Postgres => format!("SELECT pg_terminate_backend({id})"),
        TipoBanco::Mysql => format!("KILL {id}"),
        TipoBanco::Sqlserver => format!("KILL {id}"),
        TipoBanco::Sqlite => return Ok(()),
    };
    let controle = conexao.conectar(senha)?;
    controle
        .query(&sql, &[])
        .map(|_| ())
        .map_err(|e| limpar_erro(&e.to_string()))
}

// A porta digitada: vazia é a padrão; fora de 1..65535 é erro
// O MySQL fala primeiro: o servidor manda a saudação assim que aceita a conexão. Se em 4 s
// nada chega, a porta não é de um MySQL (um Postgres espera o cliente falar, e o driver
// ficaria preso até o servidor desistir, um minuto depois)
fn saudacao_mysql(host: &str, porta: u16) -> Result<(), String> {
    use std::net::ToSocketAddrs;
    let Some(endereco) = (host, porta)
        .to_socket_addrs()
        .ok()
        .and_then(|mut a| a.next())
    else {
        return Ok(());
    };
    let Ok(socket) = std::net::TcpStream::connect_timeout(&endereco, Duration::from_secs(8)) else {
        return Ok(());
    };
    let _ = socket.set_read_timeout(Some(SAUDACAO));
    let mut byte = [0u8; 1];
    match socket.peek(&mut byte) {
        Ok(n) if n > 0 => Ok(()),
        Ok(_) => Err("O servidor fechou a conexão antes de responder (a porta é mesmo de um banco desse tipo?).".into()),
        Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {
            Err(format!("O servidor em {host}:{porta} não se apresentou como MySQL em {} s (a porta é mesmo de um MySQL? A do Postgres costuma ser 5432).", SAUDACAO.as_secs()))
        }
        Err(_) => Ok(()),
    }
}

/// Quanto esperar a saudação do MySQL.
const SAUDACAO: Duration = Duration::from_secs(4);

// #region Conferir no servidor
// O tipo só com o que um nome de tipo tem (nomes, aspas, parênteses com números, colchetes):
// nada que chame função ou feche o comando
fn tipo_seguro(tipo: &str) -> bool {
    let t = tipo.trim();
    !t.is_empty()
        && !t.contains("--")
        && !t.contains("/*")
        && t.chars()
            .all(|c| c.is_alphanumeric() || " _.,()[]\"".contains(c))
        && !t.split('(').skip(1).any(|depois| {
            depois.split(')').next().is_some_and(|dentro| {
                !dentro
                    .chars()
                    .all(|c| c.is_ascii_digit() || c == ',' || c == ' ')
            })
        })
}

// O default é um literal (texto entre aspas, número, true/false): o servidor só converte, não
// roda nada
fn padrao_literal(padrao: &str) -> bool {
    let p = padrao.trim();
    let entre_aspas = p.len() >= 2
        && p.starts_with('\'')
        && p.ends_with('\'')
        && !p[1..p.len() - 1].replace("''", "").contains('\'');
    entre_aspas
        || p.parse::<f64>().is_ok()
        || ["true", "false"].contains(&p.to_lowercase().as_str())
}

/// Confere no próprio Postgres, numa transação READ ONLY com limite de 2 s, se cada tipo existe
/// e se o default (quando é um literal) cabe no tipo. Só converte valores: nada é gravado e
/// nenhuma função do usuário roda. Os campos com tipo ou default fora do seguro ficam com as
/// regras locais.
pub fn conferir_no_servidor(
    db: &Db,
    campos: &[&crate::modulos::banco::modelo::Coluna],
) -> Result<(), String> {
    // A sessão é READ ONLY (SET SESSION CHARACTERISTICS na conexão), então a transação também
    let resultado = db.transaction(|db| -> Result<(), Recusa> {
        db.execute("SET LOCAL statement_timeout = 2000", &[]).map_err(|e| Recusa(limpar_erro(&e.to_string())))?;
        for c in campos {
            // serial não é tipo (é integer com sequência); o que não for seguro fica local
            let base = c.tipo.trim().to_lowercase();
            if !tipo_seguro(&c.tipo) || base.contains("serial") {
                continue;
            }
            let padrao = c.padrao.trim();
            // Só o que o leitor seguro aceita chega ao servidor (o mesmo do DDL)
            use crate::modulos::banco::{ddl::Dialeto, seguro};
            if seguro::tipo(&c.tipo, Dialeto::Postgres).is_err() || (!padrao.is_empty() && seguro::expressao(padrao, Dialeto::Postgres, seguro::Uso::Padrao).is_err()) {
                continue;
            }
            let rotulo = format!("{} ({}{})", c.nome, c.tipo.trim(), if padrao.is_empty() { String::new() } else { format!(" default {padrao}") });
            let recusa = |erro: String| format!("o servidor recusou o campo {rotulo}: {erro}");
            // Entre aspas: a conversão é a mesma do DEFAULT (a função de entrada do tipo)
            let sql = if !padrao.is_empty() && padrao.starts_with('\'') && padrao_literal(padrao) {
                format!("SELECT CAST({padrao} AS {})", c.tipo.trim())
            } else {
                // Sem aspas (número, true/false): o DEFAULT só aceita a conversão de atribuição;
                // a categoria do tipo diz se cabe (o 1 num boolean, não)
                format!("SELECT t.typcategory::text FROM pg_type t WHERE t.oid = '{}'::regtype", c.tipo.trim().replace('\'', ""))
            };
            match db.query(&sql, &[]) {
                Err(e) => return Err(Recusa(recusa(limpar_erro(&e.to_string())))),
                Ok(linhas) if !padrao.is_empty() && !padrao.starts_with('\'') && padrao_literal(padrao) => {
                    let categoria = linhas.first().and_then(|l| l.values().first().cloned()).and_then(|v| <String as aylis::db::FromDb>::from_db(&v)).unwrap_or_default();
                    let booleano = ["true", "false"].contains(&padrao.to_lowercase().as_str());
                    let cabe = if booleano { matches!(categoria.as_str(), "B" | "S") } else { matches!(categoria.as_str(), "N" | "S") };
                    if !cabe {
                        let explica = if booleano { "true/false só cabe num boolean ou texto" } else { "um número sem aspas só cabe num campo numérico ou de texto" };
                        // A recusa é daqui (pela categoria do tipo que o catálogo deu), não do servidor
                        return Err(Recusa(format!("o campo {rotulo} não aceita esse default: {explica} (o Postgres recusaria).")));
                    }
                }
                Ok(_) => {}
            }
        }
        Ok(())
    });
    resultado.map_err(|r| r.0)
}

/// O motivo da recusa (o erro de banco que interrompe a transação vira texto).
struct Recusa(String);

impl From<aylis::db::DbError> for Recusa {
    fn from(e: aylis::db::DbError) -> Self {
        Recusa(limpar_erro(&e.to_string()))
    }
}
// #endregion

// O aviso curto para debaixo do campo (o longo vai para a mensagem da conexão)
pub const PORTA_CURTA: &str = "Use 1 a 65535";

pub fn ler_porta(texto: &str) -> Result<u16, String> {
    let texto = texto.trim();
    if texto.is_empty() {
        return Ok(0);
    }
    match texto.parse::<u32>() {
        Ok(p) if (1..=65535).contains(&p) => Ok(p as u16),
        _ => Err(format!(
            "A porta \"{texto}\" não vale: use um número de 1 a 65535 (ou deixe vazio para a padrão)."
        )),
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
            let dentro = texto[i + envoltorio.len()..]
                .trim()
                .trim_end_matches(['}', ')'])
                .trim()
                .to_string();
            texto = format!("{}{}", &texto[..i], dentro);
        }
    }
    if let Some(i) = texto.find(" (os error") {
        if let Some(fim) = texto[i..].find(')') {
            texto.replace_range(i..i + fim + 1, "");
        }
    }
    texto
        .replace('`', "")
        .trim()
        .trim_end_matches('.')
        .to_string()
}

// Os erros conhecidos (SQLite, queda da conexão) em português; None: sem tradução
pub fn erro_conhecido(erro: &str) -> Option<&'static str> {
    let m = erro.to_lowercase();
    let pares: [(&[&str], &'static str); 7] = [
        // O tipo errado: um PG respondendo ao leitor do MySQL (ou o contrário)
        (
            &[
                "unknown message tag",
                "unexpected message",
                "packet out of order",
                "malformed packet",
                "invalid packet",
                "invalid handshake",
                "unsupported protocol",
            ],
            "o servidor não respondeu no protocolo do tipo escolhido (não parece ser PostgreSQL, ou MySQL); confira o tipo da conexão",
        ),
        (
            &["unable to open database file", "(14)"],
            "não foi possível abrir o arquivo do SQLite (ele existe e você pode ler?)",
        ),
        (
            &["file is not a database", "(26)"],
            "o arquivo não é um banco SQLite (ou está corrompido)",
        ),
        (
            &["database disk image is malformed", "(11)"],
            "o arquivo do SQLite está corrompido",
        ),
        (
            &["database is locked", "(5)"],
            "o arquivo do SQLite está travado por outro programa; tente de novo",
        ),
        (
            &[
                "bytes remaining on stream",
                "connection closed",
                "connection reset",
                "broken pipe",
                "unexpected eof",
                "terminating connection",
                "server closed the connection",
            ],
            "a conexão com o servidor caiu no meio da leitura",
        ),
        (
            &["timed out", "timeout"],
            "o servidor demorou demais para responder",
        ),
    ];
    pares
        .iter()
        .find(|(chaves, _)| {
            chaves.iter().any(|c| {
                if c.starts_with('(') {
                    m.ends_with(c) || m.contains(&format!("{c}.")) || m.contains(&format!("{c} "))
                } else {
                    m.contains(c)
                }
            })
        })
        .map(|(_, msg)| *msg)
}

// A mensagem do driver em português, sem a senha, começando com maiúscula
fn traduzir_erro(erro: &str) -> String {
    maiuscula(&traduzir_erro_cru(erro))
}

// A primeira letra em maiúscula
fn maiuscula(texto: &str) -> String {
    let mut letras = texto.chars();
    letras
        .next()
        .map(|c| c.to_uppercase().chain(letras).collect())
        .unwrap_or_default()
}

// O texto entre as primeiras aspas duplas (o nome do banco no 3D000)
fn entre_aspas(texto: &str) -> Option<&str> {
    let inicio = texto.find('"')? + 1;
    let fim = texto[inicio..].find('"')? + inicio;
    Some(&texto[inicio..fim])
}

fn traduzir_erro_cru(erro: &str) -> String {
    // O nome do banco sai do erro original: a limpeza tira as crases (e `qa`loja` perderia a dele)
    let original = erro;
    let erro = &limpar_erro(erro);
    let m = erro.to_lowercase();
    if m.contains("3d000")
        || m.contains("unknown database")
        || m.contains("cannot open database")
        || (m.contains("database") && m.contains("does not exist"))
    {
        let nome = entre_aspas(original)
            .or_else(|| original.split('\'').nth(1))
            .map(|n| n.chars().filter(|c| !c.is_control()).collect::<String>());
        return match nome {
            Some(nome) => {
                format!("o banco \"{nome}\" não existe nesse servidor (confira o nome do banco).")
            }
            None => "esse banco não existe no servidor (confira o nome do banco).".into(),
        };
    }
    if m.contains("lookup address")
        || m.contains("name or service not known")
        || m.contains("no such host")
        || m.contains("nodename nor servname")
        || m.contains("temporary failure in name resolution")
        || m.contains("os error 11001)")
    {
        return "não achei esse servidor pelo nome (confira o endereço e a rede).".into();
    }
    if m.contains("refused") || m.contains("os error 10061)") {
        return "o servidor recusou a conexão nessa porta (ele está no ar? a porta é essa?)."
            .into();
    }
    if m.contains("fill whole buffer")
        || m.contains("server disconnected")
        || m.contains("disconnected")
        || m.contains("packets out of order")
        || m.contains("invalid packet")
    {
        return "o servidor fechou a conexão antes de responder (a porta é mesmo de um banco desse tipo?).".into();
    }
    if let Some(msg) = erro_conhecido(erro) {
        return format!("{msg}.");
    }
    if m.contains("password")
        || m.contains("authentication")
        || m.contains("login failed")
        || m.contains("access denied")
        || m.contains("28p01")
    {
        "o banco recusou o usuário ou a senha.".into()
    } else {
        format!("não foi possível conectar. Detalhe do servidor: {erro}.")
    }
}
// #endregion

// #region Senha no chaveiro
/// O nome do serviço no chaveiro do sistema.
const SERVICO: &str = "AuraFetch Banco";

// A entrada da conexão no chaveiro
fn entrada(conexao: &Conexao) -> Result<Entry, keyring::Error> {
    Entry::new(SERVICO, &crate::compartilhado::texto::chave_do_chaveiro(&conexao.chave()))
}

// Guarda a senha da conexão no chaveiro
pub fn guardar_senha(conexao: &Conexao, senha: &str) -> Result<(), String> {
    entrada(conexao)
        .and_then(|e| e.set_password(senha))
        .map_err(traduzir_chaveiro)
}

// A senha guardada da conexão, se houver
pub fn ler_senha(conexao: &Conexao) -> Result<Option<String>, String> {
    match entrada(conexao).and_then(|e| e.get_password()) {
        Ok(senha) => Ok(Some(senha)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(erro) => Err(traduzir_chaveiro(erro)),
    }
}

// Apaga a senha guardada (sem erro quando não havia)
// Tira a senha do chaveiro: Ok(true) se havia uma guardada, Ok(false) se não havia
pub fn esquecer_senha(conexao: &Conexao) -> Result<bool, String> {
    match entrada(conexao).and_then(|e| e.delete_credential()) {
        Ok(()) => Ok(true),
        Err(keyring::Error::NoEntry) => Ok(false),
        Err(erro) => Err(traduzir_chaveiro(erro)),
    }
}

// Os erros do chaveiro em português
fn traduzir_chaveiro(erro: keyring::Error) -> String {
    match erro {
        keyring::Error::PlatformFailure(_) | keyring::Error::NoStorageAccess(_) => {
            if cfg!(windows) {
                "o Gerenciador de Credenciais do Windows não está disponível; a senha não foi lembrada.".into()
            } else {
                "o chaveiro do sistema não está disponível (abra o GNOME Chaves ou o KWallet); a senha não foi lembrada.".into()
            }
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
        assert_eq!(
            traduzir_erro("unable to open database file: /nao/existe.db (14)"),
            "Não foi possível abrir o arquivo do SQLite (ele existe e você pode ler?)."
        );
        assert_eq!(
            traduzir_erro("file is not a database (26)"),
            "O arquivo não é um banco SQLite (ou está corrompido)."
        );
        assert!(
            erro_conhecido("bytes remaining on stream")
                .unwrap()
                .contains("caiu")
        );
        // Os da r3, todos em português e com maiúscula
        assert_eq!(
            traduzir_erro(r#"database "nao_existe_db" does not exist (3D000)"#),
            r#"O banco "nao_existe_db" não existe nesse servidor (confira o nome do banco)."#
        );
        assert!(
            traduzir_erro("failed to lookup address information: Name or service not known")
                .starts_with("Não achei esse servidor")
        );
        assert!(
            traduzir_erro("Could not connect to address 127.0.0.1:3306': Connection refused")
                .starts_with("O servidor recusou a conexão")
        );
        assert!(traduzir_erro("An error occurred during the attempt of performing I/O: failed to fill whole buffer").starts_with("O servidor fechou a conexão antes de responder"));
        assert!(traduzir_erro("server disconnected").starts_with("O servidor fechou a conexão"));
        assert!(traduzir_erro("Unknown database 'xyz'").contains(r#""xyz" não existe"#));
        // QA r18: a crase do nome fica
        assert!(
            traduzir_erro("ERROR 1049 (42000): Unknown database 'qa`loja'")
                .contains(r#""qa`loja" não existe"#)
        );
        for e in [
            "x (3D000)",
            "Name or service not known",
            "refused",
            "fill whole buffer",
            "algo estranho",
        ] {
            let t = traduzir_erro(e);
            assert!(t.starts_with(|c: char| c.is_uppercase()), "{t}");
        }
        let sqlite = Conexao {
            tipo: TipoBanco::Sqlite,
            banco: "/nao/existe/novo.db".into(),
            ..Default::default()
        };
        assert!(sqlite.validar().unwrap_err().contains("não existe"));
        assert!(!std::path::Path::new("/nao/existe/novo.db").exists());
        let pasta = Conexao {
            tipo: TipoBanco::Sqlite,
            banco: std::env::temp_dir().to_string_lossy().into_owned(),
            ..Default::default()
        };
        assert!(pasta.validar().unwrap_err().contains("pasta"));
    }

    #[test]
    fn erro_mostra_a_porta_digitada_e_nao_a_do_rele() {
        let digitada = Conexao {
            tipo: TipoBanco::Postgres,
            host: "localhost".into(),
            porta: 5442,
            banco: "b".into(),
            usuario: "u".into(),
            lembrar_senha: false,
        };
        let por = Conexao {
            host: "127.0.0.1".into(),
            porta: 41234,
            ..digitada.clone()
        };
        let e = digitada.sem_rele(
            "O servidor em 127.0.0.1:41234 não respondeu (porta 41234).",
            &por,
        );
        assert_eq!(
            e,
            "O servidor em localhost:5442 não respondeu (porta 5442)."
        );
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
        let e = limpar_erro(
            "diagrama: DriverError { Could not connect to address `127.0.0.1:3306': Connection refused (os error 111) }",
        );
        assert_eq!(
            e,
            "Could not connect to address 127.0.0.1:3306': Connection refused"
        );
        assert_eq!(
            limpar_erro("diagrama: Connection refused (os error 111)"),
            "Connection refused"
        );
        assert_eq!(
            limpar_erro("terminating connection due to administrator command (57P01) em: SELECT 1"),
            "terminating connection due to administrator command (57P01)"
        );
        let t = traduzir_erro("diagrama: Connection refused (os error 111)");
        assert!(!t.contains("diagrama:") && !t.contains("os error"), "{t}");
    }

    #[test]
    fn sqlite_so_tem_o_caminho() {
        let c = Conexao {
            tipo: TipoBanco::Sqlite,
            host: "127.0.0.1".into(),
            porta: 5442,
            banco: "/x/t.db".into(),
            usuario: "manejo".into(),
            lembrar_senha: true,
        }
        .normalizada();
        assert_eq!(
            c,
            Conexao {
                tipo: TipoBanco::Sqlite,
                banco: "/x/t.db".into(),
                ..Default::default()
            }
        );
        assert_eq!(c.chave(), "sqlite:///x/t.db");
        let pg = Conexao {
            tipo: TipoBanco::Postgres,
            host: "h".into(),
            porta: 1,
            banco: "b".into(),
            usuario: "u".into(),
            lembrar_senha: true,
        };
        assert_eq!(pg.clone().normalizada(), pg);
        assert_eq!(TipoBanco::de_chave("sqlite"), Some(TipoBanco::Sqlite));
    }

    #[test]
    fn chave_sem_senha_e_porta_padrao() {
        let c = Conexao {
            tipo: TipoBanco::Postgres,
            host: "127.0.0.1".into(),
            banco: "manejo".into(),
            usuario: "app".into(),
            ..Default::default()
        };
        assert_eq!(c.chave(), "postgres://app@127.0.0.1:5432/manejo");
        assert_eq!(
            Conexao {
                porta: 5442,
                ..c.clone()
            }
            .porta_efetiva(),
            5442
        );
    }

    #[test]
    fn valida_campos() {
        let mut c = Conexao {
            tipo: TipoBanco::Mysql,
            host: "-oProxy".into(),
            banco: "x".into(),
            usuario: "u".into(),
            ..Default::default()
        };
        assert!(c.validar().is_err());
        c.host = "db.local".into();
        assert!(c.validar().is_ok());
        c.usuario.clear();
        assert!(c.validar().is_err());
        let sqlite = Conexao {
            tipo: TipoBanco::Sqlite,
            ..Default::default()
        };
        assert!(sqlite.validar().is_err());
    }

    #[test]
    fn erro_sem_senha() {
        assert_eq!(
            traduzir_erro("password authentication failed for user x"),
            "O banco recusou o usuário ou a senha."
        );
    }
}
// #endregion
