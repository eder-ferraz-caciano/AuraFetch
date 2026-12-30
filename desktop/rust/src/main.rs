//! AuraFetch: o ponto de entrada do desktop. Gerado pela IDE do Aylis (pode editar).
// Sem console no Windows quando publicado (em desenvolvimento, a saída vai para a IDE).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

// Abre o app
fn main() -> Result<(), aylis::Error> {
    // Aberto para rodar um script (processo isolado): roda e sai, sem janela
    if aura_fetch::modulos::http::script::e_filho() {
        std::process::exit(aura_fetch::modulos::http::script::filho());
    }
    aura_fetch::compartilhado::tls::instalar_provedor();
    aura_fetch::compartilhado::janela::vigiar_abertura();
    let fim = aura_fetch::app()?.run();
    // A última gravação da coleção corre noutra thread: termina antes de sair
    aura_fetch::modulos::http::armazenamento::esperar_gravacoes();
    fim
}
