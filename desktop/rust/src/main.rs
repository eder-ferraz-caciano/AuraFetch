//! AuraFetch: o ponto de entrada do desktop. Gerado pela IDE do Aylis (pode editar).
// Sem console no Windows quando publicado (em desenvolvimento, a saída vai para a IDE).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

// Abre o app
fn main() -> Result<(), aylis::Error> {
    aura_fetch::compartilhado::memoria::limitar_arenas();
    aura_fetch::compartilhado::tls::instalar_provedor();
    aura_fetch::compartilhado::janela::vigiar_abertura();
    aura_fetch::app()?.run()
}
