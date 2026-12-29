//! AuraFetch: o ponto de entrada do desktop. Gerado pela IDE do Aylis (pode editar).
// Sem console no Windows quando publicado (em desenvolvimento, a saída vai para a IDE).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

// Abre o app (com --mcp-fluxos, serve só o MCP do Fluxos pelo stdio, sem janela)
fn main() -> Result<(), aylis::Error> {
    if std::env::args().nth(1).as_deref() == Some("--mcp-fluxos") {
        if let Err(e) = aura_fetch::modulos::fluxos::mcp::servir_stdio() {
            eprintln!("{e}");
            std::process::exit(2);
        }
        return Ok(());
    }
    aura_fetch::compartilhado::tls::instalar_provedor();
    aura_fetch::compartilhado::janela::vigiar_abertura();
    aura_fetch::app()?.run()
}
