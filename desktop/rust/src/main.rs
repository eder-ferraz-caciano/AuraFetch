//! AuraFetch: o ponto de entrada do desktop. Gerado pela IDE do Aylis (pode editar).
// Sem console no Windows quando publicado (em desenvolvimento, a saída vai para a IDE).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

// Abre o app; "testar" e "segredo" rodam no terminal, sem janela
fn main() -> Result<(), aylis::Error> {
    aura_fetch::compartilhado::tls::instalar_provedor();
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("testar") => std::process::exit(
            aura_fetch::modulos::testes_api::linha_de_comando::testar(&args[1..]),
        ),
        Some("segredo") => std::process::exit(
            aura_fetch::modulos::testes_api::linha_de_comando::segredo(&args[1..]),
        ),
        _ => {}
    }
    aura_fetch::compartilhado::janela::vigiar_abertura();
    aura_fetch::app()?.run()
}
