//! AuraFetch: o ponto de entrada do desktop. Gerado pela IDE do Aylis (pode editar).
// Sem console no Windows quando publicado (em desenvolvimento, a saída vai para a IDE).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

// Abre o app; aberto para rodar um script de pasta, roda isolado e sai (sem janela)
fn main() -> Result<(), aylis::Error> {
    aura_fetch::compartilhado::tls::instalar_provedor();
    if aura_fetch::modulos::http::script::e_filho() {
        std::process::exit(aura_fetch::modulos::http::script::filho());
    }
    aura_fetch::compartilhado::janela::vigiar_abertura();
    aura_fetch::app()?.run()
}
