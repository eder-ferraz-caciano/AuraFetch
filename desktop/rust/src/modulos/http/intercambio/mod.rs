//! Importar e exportar: cURL → requisição, requisição montada → snippet (cURL, fetch,
//! Python), coleção do React (o mesmo JSON), Postman v2.x, Insomnia v4 e OpenAPI 3 /
//! Swagger 2 (JSON ou YAML) → workspace.

use serde_json::{Map, Value};

use super::modelo::{
    self, Ambiente, ArquivoEscolhido, Auth, Banco, CampoForm, ConfigPasta, ConfigWorkspace, No,
    Par, Requisicao, Variavel,
};
use super::montagem::{self, Pedido};

// #region Assuntos
// Um arquivo por assunto; o glob mantém os caminhos de fora (runner::executar, intercambio::exportar…)
mod auxiliares;
mod colecao;
mod curl;
mod outros;
mod snippet;
mod snippet_corpo;
use auxiliares::*;
pub use colecao::*;
pub use curl::*;
use outros::*;
pub use snippet::*;
pub use snippet_corpo::*;
// #endregion

#[cfg(test)]
mod testes;
