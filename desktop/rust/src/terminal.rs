//! O AuraFetch de terminal (`aura_fetch_cli testar ...`, `aura_fetch_cli segredo NOME`). No Windows,
//! o app publicado não tem console: o terminal não mostraria nada nem esperaria o código de saída.

// Roda o comando e sai com o código dele; sem comando, mostra a ajuda
fn main() {
    use aura_fetch::modulos::testes_api::linha_de_comando;
    aura_fetch::compartilhado::tls::instalar_provedor();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let codigo = linha_de_comando::executar(&args).unwrap_or_else(|| {
        print!("{}", linha_de_comando::ajuda_geral());
        2
    });
    std::process::exit(codigo);
}
