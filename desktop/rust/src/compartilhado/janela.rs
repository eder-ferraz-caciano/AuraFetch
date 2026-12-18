//! Abertura da janela: no Wayland, se o compositor não responder à primeira janela (tela
//! apagada, sessão presa), o app ficava parado para sempre dentro do winit. O vigia espera o
//! primeiro tique do timer da janela principal; sem ele no prazo, registra no log e reabre o
//! próprio executável sem WAYLAND_DISPLAY, para subir pelo X11 (Xwayland).

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

// #region Estado
/// A janela principal já está rodando (o timer dela tiquetaqueou).
static JANELA_VIVA: AtomicBool = AtomicBool::new(false);
/// Quanto esperar a primeira janela antes de cair para o X11.
pub const PRAZO_JANELA: Duration = Duration::from_secs(5);
/// Marca a reabertura (evita cair de novo em laço).
const MARCA_X11: &str = "AURAFETCH_CAIU_PARA_X11";
// #endregion

// #region Vigia
// Avisa que a janela abriu (o timer da janela principal chama)
pub fn janela_abriu() {
    JANELA_VIVA.store(true, Ordering::SeqCst);
}

// A janela já abriu?
pub fn janela_viva() -> bool {
    JANELA_VIVA.load(Ordering::SeqCst)
}

// O backend gráfico que o winit vai usar, para o log
pub fn backend() -> &'static str {
    match (
        std::env::var_os("WAYLAND_DISPLAY").is_some(),
        std::env::var_os("DISPLAY").is_some(),
    ) {
        (true, _) => "wayland",
        (false, true) => "x11",
        _ => "nenhum (sem WAYLAND_DISPLAY nem DISPLAY)",
    }
}

// Escreve a linha de início e, no Wayland com X11 disponível, liga o vigia
pub fn vigiar_abertura() {
    let caiu = std::env::var_os(MARCA_X11).is_some();
    eprintln!(
        "aurafetch[inicio] backend gráfico: {}{}",
        backend(),
        if caiu {
            " (reaberto pelo X11 porque o Wayland não abriu a janela)"
        } else {
            ""
        }
    );
    if backend() != "wayland" || std::env::var_os("DISPLAY").is_none() || caiu {
        return;
    }
    std::thread::spawn(|| {
        let passo = Duration::from_millis(100);
        let mut esperado = Duration::ZERO;
        while esperado < PRAZO_JANELA {
            if JANELA_VIVA.load(Ordering::SeqCst) {
                return;
            }
            std::thread::sleep(passo);
            esperado += passo;
        }
        eprintln!(
            "aurafetch[erro] o compositor Wayland não abriu a janela em {} s; reabrindo pelo X11 (Xwayland)",
            PRAZO_JANELA.as_secs()
        );
        reabrir_em_x11();
    });
}

// Reaberto pelo X11 por causa do Wayland?
pub fn caiu_para_x11() -> bool {
    std::env::var_os(MARCA_X11).is_some()
}

/// O que fazer com a janela reaberta pelo X11: o Aylis centraliza com o monitor que o
/// sistema informa, e com a tela apagada ele vem com tamanho 0 (a janela abria em −599,−399).
#[derive(Debug, PartialEq)]
pub enum Ajuste {
    /// Centraliza no monitor deste índice (área útil, nunca negativa).
    Centralizar(usize),
    /// Monitor ainda sem tamanho: canto de cima à esquerda, e tenta de novo depois.
    Canto,
}

// Escolhe o ajuste: o monitor principal (ou o primeiro) com tamanho; senão, o canto
pub fn ajuste(monitores: &[aylis::core::monitors::Monitor]) -> Ajuste {
    let validos = |m: &&aylis::core::monitors::Monitor| m.width > 0 && m.height > 0;
    monitores
        .iter()
        .position(|m| m.primary && validos(&m))
        .or_else(|| monitores.iter().position(|m| validos(&m)))
        .map_or(Ajuste::Canto, Ajuste::Centralizar)
}

// Troca este processo pelo mesmo executável sem WAYLAND_DISPLAY (os sockets fecham no exec)
fn reabrir_em_x11() {
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        let Ok(exe) = std::env::current_exe() else {
            return;
        };
        let erro = std::process::Command::new(exe)
            .args(std::env::args_os().skip(1))
            .env_remove("WAYLAND_DISPLAY")
            .env(MARCA_X11, "1")
            .exec();
        eprintln!("aurafetch[erro] não reabriu pelo X11: {erro}");
        std::process::exit(1);
    }
}
// #endregion
