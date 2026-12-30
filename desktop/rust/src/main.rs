//! AuraFetch: o ponto de entrada do desktop. Gerado pela IDE do Aylis (pode editar).
// Sem console no Windows quando publicado (em desenvolvimento, a saída vai para a IDE).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

// Abre o app
fn main() -> Result<(), aylis::Error> {
    // Aberto para rodar um script (processo isolado): roda e sai, sem janela
    if aura_fetch::modulos::http::script::e_filho() {
        std::process::exit(aura_fetch::modulos::http::script::filho());
    }
    // Aberto como servidor MCP (stdio, sem janela): só lê e propõe
    if aura_fetch::modulos::mcp::servidor::pedido() {
        std::process::exit(aura_fetch::modulos::mcp::servidor::rodar());
    }
    // Build de QA: as ferramentas do MCP por HTTP em 127.0.0.1, com token
    #[cfg(feature = "qa")]
    if std::env::args().nth(1).as_deref() == Some("--mcp-http-qa") {
        let porta = std::env::args().nth(2).unwrap_or_default();
        std::process::exit(aura_fetch::modulos::mcp::qa_http::rodar(&porta));
    }
    aura_fetch::compartilhado::tls::instalar_provedor();
    aura_fetch::compartilhado::janela::vigiar_abertura();
    #[cfg(unix)]
    aura_fetch::compartilhado::sinais::bloquear();
    let app = aura_fetch::app()?;
    #[cfg(unix)]
    aura_fetch::compartilhado::sinais::vigiar(app.ui.poster());
    let fim = app.run();
    // A última gravação da coleção corre noutra thread: termina antes de sair
    aura_fetch::modulos::http::armazenamento::esperar_gravacoes();
    fim
}
