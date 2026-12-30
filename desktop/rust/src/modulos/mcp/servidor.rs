//! O servidor MCP por stdio, com o SDK oficial (`rmcp`). Só traduz o protocolo: a lógica
//! (interruptor, auditoria, leitura e propostas) está em `ferramentas`.

use std::sync::Arc;

use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, Implementation, InitializeResult,
    ListToolsResult, PaginatedRequestParams, ServerCapabilities, Tool, ToolAnnotations,
};
use rmcp::service::{RequestContext, RoleServer};
use rmcp::{ErrorData, ServerHandler, ServiceExt};

use super::ferramentas;

// #region Servidor
/// O servidor (sem estado: cada chamada lê a coleção de novo).
#[derive(Clone, Default)]
pub struct Servidor;

// As ferramentas no formato do protocolo
pub fn ferramentas_mcp() -> Vec<Tool> {
    ferramentas::definicoes()
        .into_iter()
        .map(|d| {
            let esquema = d.esquema.as_object().cloned().unwrap_or_default();
            let mut anotacoes = ToolAnnotations::new();
            anotacoes.read_only_hint = Some(d.so_leitura);
            anotacoes.destructive_hint = Some(false);
            anotacoes.open_world_hint = Some(false);
            Tool::new(d.nome, d.descricao, Arc::new(esquema)).with_annotations(anotacoes)
        })
        .collect()
}

impl ServerHandler for Servidor {
    // Nome, capacidades e as instruções para o assistente
    fn get_info(&self) -> InitializeResult {
        InitializeResult::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("aurafetch", env!("CARGO_PKG_VERSION")))
            .with_instructions(format!(
                "AuraFetch: cliente HTTP. Ferramentas só de leitura; propor_envio só cria um pedido que o usuário confirma na tela (nunca em produção). {}",
                ferramentas::AVISO
            ))
    }

    // A lista das ferramentas
    async fn list_tools(
        &self,
        _pedido: Option<PaginatedRequestParams>,
        _contexto: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        Ok(ListToolsResult::with_all_items(ferramentas_mcp()))
    }

    // Uma chamada: roda fora do laço do tokio (lê disco) e devolve JSON em texto
    async fn call_tool(
        &self,
        pedido: CallToolRequestParams,
        _contexto: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let nome = pedido.name.to_string();
        let argumentos = pedido.arguments.map(serde_json::Value::Object).unwrap_or(serde_json::Value::Null);
        let r = tokio::task::spawn_blocking(move || ferramentas::chamar(&nome, &argumentos))
            .await
            .unwrap_or_else(|_| Err("Falha interna ao executar a ferramenta.".into()));
        let resultado = match r {
            Ok(v) => CallToolResult::success(vec![ContentBlock::text(serde_json::to_string_pretty(&v).unwrap_or_default())]),
            Err(e) => CallToolResult::error(vec![ContentBlock::text(e)]),
        };
        Ok(CallToolResponse::Complete(resultado))
    }
}
// #endregion

// #region Execução
// O app foi aberto como servidor MCP? (`aura_fetch --mcp`)
pub fn pedido() -> bool {
    std::env::args().nth(1).as_deref() == Some("--mcp")
}

// `aura_fetch --mcp`: serve por stdio até o cliente fechar. Este processo nunca envia nada.
pub fn rodar() -> i32 {
    let runtime = match tokio::runtime::Builder::new_current_thread().enable_all().build() {
        Ok(r) => r,
        Err(e) => {
            eprintln!("aura_fetch --mcp: {e}");
            return 1;
        }
    };
    let r: Result<(), String> = runtime.block_on(async {
        let servico = Servidor.serve(rmcp::transport::stdio()).await.map_err(|e| e.to_string())?;
        servico.waiting().await.map_err(|e| e.to_string())?;
        Ok(())
    });
    match r {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("aura_fetch --mcp: {e}");
            1
        }
    }
}
// #endregion
