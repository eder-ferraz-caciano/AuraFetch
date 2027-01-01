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
    limpar_pastas_de_testes_antigos();
    modulos::http::armazenamento::usar_pasta(
        std::env::temp_dir().join(format!("{PREFIXO_TESTES}{}", std::process::id())),
    );
    app()
}

/// O começo do nome da pasta de dados de cada processo de teste (o resto é o pid).
const PREFIXO_TESTES: &str = "aurafetch-testes-";

// Apaga, uma vez por processo, as pastas de teste de processos que já terminaram (não há
// dono para um guard com Drop: o app de teste vive até o fim do processo). Só toca em pastas
// com o prefixo e um pid que não existe mais, então testes rodando em paralelo ficam intactos
fn limpar_pastas_de_testes_antigos() {
    static FEITO: std::sync::Once = std::sync::Once::new();
    FEITO.call_once(|| {
        let Ok(entradas) = std::fs::read_dir(std::env::temp_dir()) else {
            return;
        };
        for entrada in entradas.flatten() {
            let nome = entrada.file_name();
            let Some(pid) = nome
                .to_str()
                .and_then(|n| n.strip_prefix(PREFIXO_TESTES))
                .and_then(|p| p.parse::<u32>().ok())
            else {
                continue;
            };
            let vivo = pid == std::process::id() || pode_estar_vivo(pid, &entrada);
            if !vivo && entrada.file_type().is_ok_and(|t| t.is_dir()) {
                std::fs::remove_dir_all(entrada.path()).ok();
            }
        }
    });
}

// O dono da pasta ainda pode estar rodando? Sem /proc (Windows) não dá para saber pelo pid: só
// uma pasta parada há mais de um dia conta como velha
fn pode_estar_vivo(pid: u32, entrada: &std::fs::DirEntry) -> bool {
    if cfg!(target_os = "linux") {
        return std::path::Path::new(&format!("/proc/{pid}")).exists();
    }
    entrada
        .metadata()
        .and_then(|m| m.modified())
        .ok()
        .and_then(|m| m.elapsed().ok())
        .is_none_or(|idade| idade < std::time::Duration::from_secs(24 * 60 * 60))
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
