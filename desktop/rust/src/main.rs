//! AuraFetch: o ponto de entrada do desktop. Gerado pela IDE do Aylis (pode editar).
// Sem console no Windows quando publicado (em desenvolvimento, a saída vai para a IDE).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

// Abre o app; "testar" e "segredo" rodam no terminal, sem janela (e --mcp-fluxos [--banco
// arquivo] serve só o MCP do Fluxos pelo stdio)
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
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("--mcp-fluxos") {
        let banco = match (args.get(2).map(String::as_str), args.get(3)) {
            (Some("--banco"), Some(c)) => {
                Some(std::path::absolute(c).unwrap_or_else(|_| std::path::PathBuf::from(c)))
            }
            (None, _) => None,
            _ => {
                eprintln!("Uso: --mcp-fluxos [--banco arquivo.db]");
                std::process::exit(2);
            }
        };
        if let Err(e) = aura_fetch::modulos::fluxos::mcp::servir_stdio(banco) {
            eprintln!("{e}");
            std::process::exit(2);
        }
        return Ok(());
    }
    aura_fetch::compartilhado::memoria::limitar_arenas();
    aura_fetch::compartilhado::tls::instalar_provedor();
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(codigo) = aura_fetch::modulos::testes_api::linha_de_comando::executar(&args) {
        std::process::exit(codigo);
    }
    aura_fetch::compartilhado::janela::vigiar_abertura();
    #[cfg(unix)]
    aura_fetch::compartilhado::sinais::bloquear();
    let app = aura_fetch::app()?;
    #[cfg(unix)]
    aura_fetch::compartilhado::sinais::vigiar(app.ui.poster());
    let fim = app.run();
    // A câmera aceita uma sessão por vez: sai só depois de encerrar a dela
    aura_fetch::modulos::rtsp::ponte::esperar_sessoes(std::time::Duration::from_secs(1));
    // A última gravação da coleção corre noutra thread: termina antes de sair
    aura_fetch::modulos::http::armazenamento::esperar_gravacoes();
    fim
}
