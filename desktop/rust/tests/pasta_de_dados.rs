//! Com AURAFETCH_DADOS, o LocalStorage (câmeras, tema) também mora nessa pasta, não no
//! ~/.config/aura_fetch/storage.json compartilhado entre instâncias.

// #region Teste
#[test]
fn local_storage_vai_para_a_pasta_de_dados() {
    let pasta = std::env::temp_dir().join(format!("af-dados-{}", std::process::id()));
    // SAFETY: este binário de teste tem um só teste; nada lê o ambiente em paralelo aqui
    unsafe {
        std::env::set_var("AURAFETCH_DADOS", &pasta);
    }
    let mut h = aura_fetch::app_de_teste().expect("app").headless();
    h.resize(1280.0, 800.0);
    h.settle();
    let storage = h.ui.services_mut().storage.as_mut().expect("storage");
    storage.set("teste.chave", "valor").unwrap();
    let gravado = std::fs::read_to_string(pasta.join("storage.json")).expect("storage.json");
    assert!(gravado.contains("\"teste.chave\": \"valor\""), "{gravado}");
    std::fs::remove_dir_all(&pasta).ok();
}
// #endregion
