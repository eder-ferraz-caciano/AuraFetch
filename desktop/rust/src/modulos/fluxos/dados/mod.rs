//! O SQLite local do Fluxos: abre o arquivo, cria/atualiza o esquema e dá as consultas por
//! assunto (projetos, tabelas, fluxos, propostas, layout, auditoria). Sem ORM: só SQL com
//! parâmetros nomeados.

pub mod areas;
pub mod auditoria;
pub mod config;
pub mod fluxos;
pub mod layout;
pub mod projetos;
pub mod propostas;
pub mod tabelas;

use std::path::{Path, PathBuf};
use std::time::Duration;

use aylis::core::providers::DatabaseProvider;
use aylis::db::{Db, DbPool, DbPoolSettings, DbSettings};

// #region Esquema
/// A versão do esquema (o `user_version` do SQLite).
const VERSAO: i64 = 2;

/// O esquema inteiro: um projeto tem tabelas, fluxos e ações; apagar o projeto leva tudo.
const ESQUEMA: &str = "
create table if not exists projeto (
    id integer primary key,
    nome text not null unique check (length(trim(nome)) between 1 and 120),
    descricao text not null default '',
    criado_em text not null default (datetime('now'))
);
create table if not exists tabela (
    id integer primary key,
    projeto_id integer not null references projeto(id) on delete cascade,
    schema_nome text not null default '',
    nome text not null check (length(trim(nome)) between 1 and 120),
    descricao text not null default '',
    area_id integer references area(id) on delete set null,
    unique (projeto_id, nome)
);
create table if not exists area (
    id integer primary key,
    projeto_id integer not null references projeto(id) on delete cascade,
    nome text not null check (length(trim(nome)) between 1 and 80),
    cor text not null default '',
    pai_id integer references area(id) on delete set null,
    recolhida integer not null default 0,
    unique (projeto_id, nome)
);
create table if not exists campo (
    id integer primary key,
    tabela_id integer not null references tabela(id) on delete cascade,
    ordem integer not null default 0,
    nome text not null check (length(trim(nome)) between 1 and 120),
    tipo text not null default '',
    pk integer not null default 0,
    nulo integer not null default 1,
    padrao text not null default '',
    descricao text not null default '',
    fk_tabela text not null default '',
    fk_campo text not null default '',
    unique (tabela_id, nome)
);
create table if not exists indice (
    id integer primary key,
    tabela_id integer not null references tabela(id) on delete cascade,
    nome text not null,
    unico integer not null default 0,
    campos text not null default ''
);
create table if not exists acao (
    id integer primary key,
    projeto_id integer not null references projeto(id) on delete cascade,
    nome text not null check (length(trim(nome)) between 1 and 160),
    descricao text not null default '',
    unique (projeto_id, nome)
);
create table if not exists operacao (
    id integer primary key,
    acao_id integer not null references acao(id) on delete cascade,
    ordem integer not null default 0,
    tabela text not null,
    campo text not null default '',
    operacao text not null check (operacao in ('INSERT', 'UPDATE', 'SELECT', 'DELETE'))
);
create table if not exists fluxo (
    id integer primary key,
    projeto_id integer not null references projeto(id) on delete cascade,
    nome text not null check (length(trim(nome)) between 1 and 120),
    descricao text not null default '',
    unique (projeto_id, nome)
);
create table if not exists passo (
    id integer primary key,
    fluxo_id integer not null references fluxo(id) on delete cascade,
    ordem integer not null default 0,
    nome text not null default '',
    acao_id integer references acao(id) on delete set null
);
create table if not exists proposta (
    id integer primary key,
    projeto_id integer not null references projeto(id) on delete cascade,
    titulo text not null check (length(trim(titulo)) between 1 and 200),
    justificativa text not null default '',
    origem text not null default 'ui',
    estado text not null default 'rascunho'
        check (estado in ('rascunho', 'pendente', 'aceita', 'recusada')),
    mudancas text not null default '[]',
    criada_em text not null default (datetime('now')),
    decidida_em text
);
create table if not exists layout (
    projeto_id integer not null references projeto(id) on delete cascade,
    visao text not null,
    no text not null,
    x real not null,
    y real not null,
    estilo text not null default '',
    primary key (projeto_id, visao, no)
);
create table if not exists auditoria (
    id integer primary key,
    quando text not null default (datetime('now')),
    origem text not null,
    ferramenta text not null,
    argumentos text not null default '',
    resultado text not null default ''
);
create table if not exists config (
    chave text primary key,
    valor text not null
);
create index if not exists ix_operacao_acao on operacao(acao_id, ordem);
create index if not exists ix_passo_fluxo on passo(fluxo_id, ordem);
create index if not exists ix_tabela_projeto on tabela(projeto_id);
create index if not exists ix_campo_tabela on campo(tabela_id, ordem);
";
// #endregion

// #region Banco
/// O arquivo do Fluxos aberto (um pool pequeno: com o WAL, leitura não espera gravação).
#[derive(Clone)]
pub struct Banco {
    pool: DbPool,
    caminho: PathBuf,
}

impl Banco {
    // O arquivo padrão: fluxos.db na pasta de dados do app
    pub fn caminho_padrao() -> Result<PathBuf, String> {
        Ok(crate::modulos::http::armazenamento::pasta_dados()?.join("fluxos.db"))
    }

    // Abre (ou cria) o arquivo e acerta o esquema
    pub fn abrir(caminho: &Path) -> Result<Banco, String> {
        if let Some(pasta) = caminho.parent() {
            std::fs::create_dir_all(pasta)
                .map_err(|e| format!("Não foi possível criar a pasta {}: {e}", pasta.display()))?;
        }
        let driver = aylis::db::SqliteDriver::default().driver()?;
        let pool = DbPool::new(
            driver,
            DbSettings {
                database: caminho.to_string_lossy().into_owned(),
                statement_timeout: Duration::from_secs(20),
                application: "AuraFetch (Fluxos)".into(),
                ..DbSettings::default()
            },
            DbPoolSettings {
                name: "fluxos".into(),
                size: 4,
                ..Default::default()
            },
        );
        let banco = Banco {
            pool,
            caminho: caminho.to_path_buf(),
        };
        banco.migrar()?;
        Ok(banco)
    }

    // Uma conexão do pool
    pub fn db(&self) -> Result<Db, String> {
        let db = self
            .pool
            .connect()
            .map_err(|e| format!("Não foi possível abrir {}: {e}", self.caminho.display()))?;
        db.set_quiet(true);
        Ok(db)
    }

    // O arquivo aberto
    pub fn caminho(&self) -> &Path {
        &self.caminho
    }

    // Cria o esquema na primeira vez; versão mais nova que a do app é recusada
    fn migrar(&self) -> Result<(), String> {
        let db = self.db()?;
        let atual: i64 = db.value("pragma user_version", &[]).map_err(erro)?;
        if atual > VERSAO {
            return Err(format!(
                "O arquivo {} é de uma versão mais nova do AuraFetch (esquema {atual}).",
                self.caminho.display()
            ));
        }
        db.transaction(|db| -> Result<(), String> {
            // v1 → v2: as áreas (a tabela `area` vem do esquema; a coluna, daqui)
            if atual == 1 {
                db.execute(
                    "alter table tabela add column area_id integer references area(id) on delete set null",
                    &[],
                )
                .map_err(erro)?;
            }
            for comando in ESQUEMA.split(';').map(str::trim).filter(|c| !c.is_empty()) {
                db.execute(comando, &[]).map_err(erro)?;
            }
            db.execute(&format!("pragma user_version = {VERSAO}"), &[])
                .map_err(erro)?;
            Ok(())
        })
    }
}

// O erro do banco em texto para a tela
pub fn erro(e: aylis::db::DbError) -> String {
    let texto = e.to_string();
    if texto.contains("UNIQUE") {
        return "Já existe um item com esse nome.".into();
    }
    if texto.contains("CHECK") {
        return "Valor fora do permitido (nome vazio ou longo demais).".into();
    }
    texto
}
// #endregion

#[cfg(test)]
pub mod teste {
    use super::*;

    // Um banco novo numa pasta temporária só deste teste
    pub fn banco_temporario(nome: &str) -> Banco {
        let pasta = std::env::temp_dir().join(format!(
            "aurafetch-fluxos-{}-{nome}-{}",
            std::process::id(),
            rand::random::<u32>()
        ));
        Banco::abrir(&pasta.join("fluxos.db")).expect("abrir o banco de teste")
    }
}
