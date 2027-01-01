//! AuraFetch: o aplicativo. Criado pela IDE do Aylis (o código é seu; o que a IDE refaz fica
//! em `generated/`).

/// O que a IDE gera: as structs dos forms, o acesso tipado e o registro (e os arquivos
/// dos forms, em `src/forms/`).
#[rustfmt::skip]
#[path = "../generated/mod.rs"]
pub mod generated;

/// O que mais de uma ferramenta usa (varrer pasta, ler arquivos).
pub mod compartilhado;

/// A lógica de cada ferramenta, sem tela.
pub mod modulos;

/// Cria o aplicativo: tema, idioma, assets e os forms marcados como "criar no início",
/// com os handlers de todos os forms registrados.
///
/// No desenvolvimento os arquivos vêm da pasta do projeto; no aplicativo publicado,
/// de dentro do executável.
pub fn app() -> Result<aylis::Application, aylis::Error> {
    compartilhado::tls::instalar_provedor();
    let mut app = aylis::Application::bundled(aylis::include_project!())?;
    generated::register(&mut app.ui);
    compartilhado::realce::registrar();
    app.ui
        .register_class::<modulos::banco::diagrama_er::DiagramaEr>("AuraFetch");
    app.ui
        .register_class::<modulos::fluxos::canvas::CanvasFluxos>("AuraFetch");
    compartilhado::erros::instalar();
    Ok(app)
}

/// O app para os testes: a coleção do HTTP fica numa pasta temporária, nunca na do usuário.
pub fn app_de_teste() -> Result<aylis::Application, aylis::Error> {
    compartilhado::tls::instalar_provedor();
    // Os segredos do HTTP numa memória do processo, nunca no chaveiro do usuário
    modulos::http::segredos::usar_cofre(Box::new(modulos::http::segredos::Memoria::default()));
    // No Windows o chaveiro está sempre aberto: Banco e RTSP usam o de mentira nos testes
    #[cfg(windows)]
    keyring::set_default_credential_builder(keyring::mock::default_credential_builder());
    modulos::http::armazenamento::usar_pasta(
        std::env::temp_dir().join(format!("aurafetch-testes-{}", std::process::id())),
    );
    app()
}

/// Android: a NativeActivity carrega a biblioteca e chama esta função.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(android: aylis::platform::android::AndroidApp) {
    aylis::run_android(android, app);
}

/// Navegador: a página chama esta função depois de carregar o WebAssembly.
#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn aylis_start() {
    aylis::run_web(app);
}
