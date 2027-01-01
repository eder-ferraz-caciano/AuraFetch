//! O erro do player quando falta o GStreamer ou o decodificador do vídeo (H.264/H.265): a
//! mensagem crua ("missing a plug-in", "No decoder available") vira o que instalar.

// #region Explicação
/// O que instalar no Fedora para o vídeo das câmeras (H.264 e H.265).
pub const PACOTES: &str = "gstreamer1-plugins-base gstreamer1-plugins-good gstreamer1-plugin-libav";

// Diz o que instalar quando o erro é de decodificador ou de GStreamer ausente; senão, None
pub fn explicar(erro: &str) -> Option<String> {
    explicar_em(erro, cfg!(windows))
}

// A explicação para o sistema dado (separada para testar os dois)
fn explicar_em(erro: &str, windows: bool) -> Option<String> {
    let e = erro.to_lowercase();
    // O player do Windows é o Media Foundation: não há pacote do Fedora para instalar
    if windows {
        return e.contains("não suportado pelo sistema").then(|| {
            "O Windows não conseguiu abrir o vídeo ao vivo desta câmera (RTSP).\nTente Foto ou Ver MJPEG, se a câmera tiver HTTP.".into()
        });
    }
    let codec = if e.contains("h265") || e.contains("h.265") || e.contains("hevc") {
        "H.265"
    } else if e.contains("h264") || e.contains("h.264") {
        "H.264"
    } else {
        "do vídeo"
    };
    if e.contains("gstreamer não instalado") || e.contains("gstreamer: falta") {
        return Some(format!(
            "O GStreamer não está instalado, e é ele que mostra o vídeo das câmeras.\nInstale com:\n  sudo dnf install {PACOTES}\ne abra o AuraFetch de novo."
        ));
    }
    let falta = e.contains("missing a plug-in")
        || e.contains("no decoder available")
        || e.contains("missing plugin")
        || e.contains("não suportado pelo sistema")
        || e.contains("no suitable plugins");
    falta.then(|| {
        format!(
            "Falta o decodificador {codec} no GStreamer (a câmera manda o vídeo, mas o sistema não sabe abrir).\nInstale com:\n  sudo dnf install {PACOTES}\ne clique em Ver ao vivo de novo."
        )
    })
}
// #endregion

#[cfg(test)]
mod testes {
    use super::*;

    // No Windows, nada de mandar instalar pacote do Fedora
    #[test]
    fn no_windows_nao_cita_o_fedora() {
        let m = explicar_em("Formato não suportado pelo sistema", true).unwrap();
        assert!(m.contains("Windows") && !m.contains("dnf"), "{m}");
        assert_eq!(explicar_em("conexão recusada", true), None);
    }

    // As mensagens do GStreamer sem decodificador viram o que instalar
    #[test]
    fn sem_decodificador_diz_o_que_instalar() {
        let m =
            explicar_em("Your GStreamer installation is missing a plug-in. (video/x-h265)", false).unwrap();
        assert!(
            m.contains("H.265") && m.contains("gstreamer1-plugin-libav"),
            "{m}"
        );
        let m = explicar_em("No decoder available for type 'video/x-h264'", false).unwrap();
        assert!(m.contains("H.264"));
        let m = explicar_em("GStreamer não instalado (libgstreamer-1.0.so.0)", false).unwrap();
        assert!(m.starts_with("O GStreamer não está instalado"));
    }

    // Outros erros (rede, senha) ficam como estão
    #[test]
    fn outros_erros_nao_mudam() {
        assert_eq!(
            explicar_em("Could not connect to server: Connection refused", false),
            None
        );
    }
}
