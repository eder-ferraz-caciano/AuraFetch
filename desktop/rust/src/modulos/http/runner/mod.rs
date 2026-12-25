//! Runner declarativo: uma sequência de passos (requisições da pasta ou da coleção) com
//! extrações para variáveis e asserções, escrita como texto simples, uma instrução por linha.
//! Não roda código: só o que está descrito aqui (substitui os scripts JavaScript).
//!
//! ```text
//! repetir 2
//! intervalo 500ms
//! parar na falha
//! definir usuario = admin -> ambiente
//!
//! passo Login
//!   token = json $.token -> ambiente
//!   espera status = 200
//!   espera tempo < 800ms
//!
//! passo Pedidos / Listar
//!   espera json data.items[0].id = 7
//!   espera header Content-Type contém json
//! ```

use super::envio::{self, Resposta};
use super::modelo::{self, Banco, No, Variavel};
use super::montagem;
use serde::Serialize;
use serde_json::Value;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

// #region Assuntos
// Um arquivo por assunto; o glob mantém os caminhos de fora (runner::executar, intercambio::exportar…)
mod caminho_json;
mod conversao;
mod execucao;
mod leitura;
mod relatorio;
pub use caminho_json::*;
pub use conversao::*;
pub use execucao::*;
pub use leitura::*;
pub use relatorio::*;
// #endregion

// #region Tipos
/// Onde uma variável é gravada.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Escopo {
    Ambiente,
    Global,
    Pasta,
}

/// De onde vem o valor extraído.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "lowercase", tag = "de", content = "caminho")]
pub enum Origem {
    Json(String),
    Header(String),
    Status,
}

/// `variavel = json $.token -> ambiente`
#[derive(Debug, Clone, PartialEq)]
pub struct Extracao {
    pub variavel: String,
    pub origem: Origem,
    pub escopo: Escopo,
}

/// `definir variavel = valor -> escopo` (o valor aceita {{variaveis}})
#[derive(Debug, Clone, PartialEq)]
pub struct Definicao {
    pub variavel: String,
    pub valor: String,
    pub escopo: Escopo,
}

/// O que a asserção compara.
#[derive(Debug, Clone, PartialEq)]
pub enum Alvo {
    Status,
    Json(String),
    Header(String),
    Tempo,
    /// O corpo inteiro como texto (`espera corpo contém ok`).
    Corpo,
}

/// A comparação.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Operador {
    Igual,
    Diferente,
    Contem,
    Menor,
    Existe,
}

/// `espera status = 200`, `espera json $.nome contém Ana`, `espera tempo < 800ms`…
#[derive(Debug, Clone, PartialEq)]
pub struct Assercao {
    pub alvo: Alvo,
    pub operador: Operador,
    pub valor: String,
    /// O texto da linha, para o relatório.
    pub texto: String,
}

/// Um passo: a requisição (pelo nome ou caminho dentro da pasta) e o que fazer com a resposta.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Passo {
    pub requisicao: String,
    pub linha: usize,
    pub definicoes: Vec<Definicao>,
    pub extracoes: Vec<Extracao>,
    pub assercoes: Vec<Assercao>,
}

/// O Runner lido do texto.
#[derive(Debug, Clone, PartialEq)]
pub struct Plano {
    pub repetir: u32,
    pub intervalo: Duration,
    pub parar_na_falha: bool,
    pub definicoes: Vec<Definicao>,
    pub passos: Vec<Passo>,
}

impl Default for Plano {
    fn default() -> Self {
        Plano {
            repetir: 1,
            intervalo: Duration::ZERO,
            parar_na_falha: true,
            definicoes: Vec::new(),
            passos: Vec::new(),
        }
    }
}

/// Limites (o Runner não pode travar o app nem martelar um servidor).
pub const MAX_REPETIR: u32 = 1000;
pub const MAX_INTERVALO: Duration = Duration::from_secs(600);
pub const MAX_PASSOS: usize = 500;

/// O texto de ajuda (placeholder do editor).
pub const EXEMPLO: &str = "# Um passo por requisição desta pasta, na ordem\nrepetir 1\nintervalo 0ms\nparar na falha\n\npasso Login\n  token = json $.token -> ambiente\n  espera status = 200\n  espera tempo < 800ms\n\npasso Listar pedidos\n  espera json data.items[0].id = 7\n  espera header Content-Type contém json";
// #endregion

#[cfg(test)]
mod testes;
