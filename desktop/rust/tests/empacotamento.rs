//! Empacotamento: o RPM leva o atalho, o ícone e a licença, e pede o GStreamer do vídeo.

use std::path::Path;

// #region Auxiliares
// Lê um arquivo da pasta desktop/
fn ler(caminho: &str) -> String {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    std::fs::read_to_string(base.join(caminho)).unwrap_or_else(|e| panic!("{caminho}: {e}")).replace("\r\n", "\n")
}
// #endregion

// #region Testes
// O atalho abre o binário instalado, com o ícone e a classe da janela certos
#[test]
fn atalho_do_menu() {
    let atalho = ler("empacotamento/linux/aurafetch.desktop");
    for linha in [
        "Exec=aurafetch",
        "Icon=aurafetch",
        "StartupWMClass=aura-fetch",
        "Type=Application",
    ] {
        assert!(atalho.lines().any(|l| l == linha), "falta {linha}");
    }
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    assert!(base.join("empacotamento/linux/aurafetch.png").is_file());
    assert!(ler("LICENSE").starts_with("MIT License"));
}

// O RPM pede o GStreamer e recomenda o libav (H.265), e instala os quatro arquivos
#[test]
fn rpm_pede_o_gstreamer() {
    let spec = ler("empacotamento/linux/aurafetch.spec");
    for linha in [
        "Requires:       gstreamer1-plugins-base",
        "Requires:       gstreamer1-plugins-good",
        "Recommends:     gstreamer1-plugin-libav",
        "Recommends:     onnxruntime",
        "%{_bindir}/aurafetch",
        "%{_datadir}/applications/aurafetch.desktop",
        "%{_datadir}/icons/hicolor/256x256/apps/aurafetch.png",
    ] {
        assert!(spec.contains(linha), "falta {linha}");
    }
    // O README ensina a instalar o libav (sem ele não há H.265)
    assert!(ler("README.md").contains("sudo dnf install gstreamer1-plugin-libav"));
}
// #endregion

// O .spec aponta o repositório de verdade, e o .desktop casa com a classe da janela
// (WM_CLASS "aura-fetch" conferido no binário do RPM: o nome do projeto, não do executável)
#[test]
fn url_e_classe_da_janela() {
    let spec = ler("empacotamento/linux/aurafetch.spec");
    assert!(spec.contains("URL:            https://github.com/eder-ferraz-caciano/AuraFetch\n"));
    assert!(
        !spec.contains("URL:            https://github.com/\n"),
        "URL de exemplo"
    );
    let atalho = ler("empacotamento/linux/aurafetch.desktop");
    assert!(atalho.contains("StartupWMClass=aura-fetch\n"));
    let projeto = ler("AuraFetch.aylisproj");
    assert!(
        projeto.contains("\"name\": \"AuraFetch\""),
        "a classe vem deste nome"
    );
}
