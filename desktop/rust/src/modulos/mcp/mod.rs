//! Servidor MCP do AuraFetch: um assistente de IA pode LER a coleção (workspaces, pastas,
//! requisições, ambientes e histórico, com os segredos mascarados) e PROPOR o envio de uma
//! requisição. Nada é enviado por aqui: a proposta vira um pedido que o usuário confirma na tela;
//! em produção, o MCP nem propõe.
//!
//! - Desligado por padrão; o interruptor fica na aba "Assistente" do workspace.
//! - Só stdio (`aura_fetch --mcp`): nenhuma porta aberta.
//! - Toda chamada entra no registro de auditoria (só acrescenta, com os segredos ocultos).
//! - Texto que veio de fora (nomes, URLs, headers) sai marcado como dado não confiável.

/// Interruptor, registro de auditoria e fila de propostas, em arquivos da pasta de dados.
pub mod arquivos;

/// As ferramentas: definição, validação dos argumentos e execução (sem rede).
pub mod ferramentas;

/// Ocultar segredos e limpar texto de fora.
pub mod redigir;

/// O transporte stdio com o SDK oficial (`rmcp`).
pub mod servidor;

/// As mesmas ferramentas por HTTP em 127.0.0.1, com token: só no build de QA.
#[cfg(feature = "qa")]
pub mod qa_http;
