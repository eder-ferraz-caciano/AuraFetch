//! Testes de API: suítes em YAML (versionáveis no repositório do projeto testado), cada caso
//! com a requisição e o que se espera dela. O AuraFetch roda tudo, na tela ou pela linha de
//! comando (`aura_fetch testar`), e mostra o que passou e o que falhou, asserção por asserção.
//!
//! ```yaml
//! nome: Animais
//! ambientes:
//!   dev: { base: http://localhost:3333, senha: "chaveiro:manejo-dev" }
//! antes:
//!   - nome: Login
//!     pedido: { metodo: POST, url: "{{base}}/sessoes", corpo: { email: ana@x, senha: "{{senha}}" } }
//!     espera: { status: 200 }
//!     extrair: { token: $.token }
//! casos:
//!   - nome: Lista animais
//!     pedido: { url: "{{base}}/animais", headers: { Authorization: "Bearer {{token}}" } }
//!     espera:
//!       status: 2xx
//!       tempo_max_ms: 800
//!       json:
//!         - { caminho: $.dados, tipo: array }
//!         - { caminho: $.dados[0].brinco, existe: true }
//! ```

// #region Assuntos
pub mod assercoes;
pub mod esquema;
pub mod execucao;
pub mod exibicao;
pub mod historico;
pub mod importacao;
pub mod linha_de_comando;
pub mod mascara;
pub mod rascunho;
pub mod relatorio;
pub mod snapshot;
pub mod suite;
pub mod variaveis;
// #endregion
