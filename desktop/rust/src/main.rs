//! AuraFetch: o ponto de entrada do desktop. Gerado pela IDE do Aylis (pode editar).
// Sem console no Windows quando publicado (em desenvolvimento, a saída vai para a IDE).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

// Abre o app (com --mcp-fluxos [--banco arquivo], serve só o MCP do Fluxos pelo stdio, sem janela)
fn main() -> Result<(), aylis::Error> {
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
    aura_fetch::compartilhado::tls::instalar_provedor();
    aura_fetch::compartilhado::janela::vigiar_abertura();
    aura_fetch::app()?.run()
}
