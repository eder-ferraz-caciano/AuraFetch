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

// O ponto que centraliza a janela (largura × altura físicas) na área dada, nunca negativo
pub fn centro(area: (i32, i32, u32, u32), janela: (u32, u32)) -> (i32, i32) {
    let (x, y, largura, altura) = area;
    let meio = |inicio: i32, tela: u32, lado: u32| inicio + (tela.saturating_sub(lado) / 2) as i32;
    (
        meio(x, largura, janela.0).max(x),
        meio(y, altura, janela.1).max(y),
    )
}

// A área do monitor principal pelo próprio X11 (RandR; senão a tela inteira). Reaberto pelo
// X11, o Aylis pode não receber o tamanho do monitor (a janela ficava no canto, −599,−399).
#[cfg(target_os = "linux")]
pub fn area_x11() -> Option<(i32, i32, u32, u32)> {
    use x11rb::connection::Connection;
    use x11rb::protocol::randr::ConnectionExt as _;
    let (conexao, tela) = x11rb::connect(None).ok()?;
    let raiz = conexao.setup().roots.get(tela)?;
    let monitores = conexao
        .randr_get_monitors(raiz.root, true)
        .ok()
        .and_then(|c| c.reply().ok())
        .map(|r| r.monitors)
        .unwrap_or_default();
    let validos: Vec<_> = monitores
        .iter()
        .filter(|m| m.width > 0 && m.height > 0)
        .collect();
    let escolhido = validos.iter().find(|m| m.primary).or(validos.first());
    match escolhido {
        Some(m) => Some((m.x.into(), m.y.into(), m.width.into(), m.height.into())),
        None if raiz.width_in_pixels > 0 && raiz.height_in_pixels > 0 => Some((
            0,
            0,
            raiz.width_in_pixels.into(),
            raiz.height_in_pixels.into(),
        )),
        None => None,
    }
}

// Grava a posição nas dicas da janela (WM_NORMAL_HINTS) deste processo: o MoveTo move a
// janela, mas as dicas ficavam com a conta do monitor sem tamanho (−599,−399)
#[cfg(target_os = "linux")]
pub fn dicas_x11(x: i32, y: i32) -> bool {
    use x11rb::connection::Connection;
    use x11rb::properties::{WmSizeHints, WmSizeHintsSpecification};
    use x11rb::protocol::xproto::{AtomEnum, ConnectionExt as _};
    let Ok((conexao, tela)) = x11rb::connect(None) else {
        return false;
    };
    let Some(raiz) = conexao.setup().roots.get(tela).map(|r| r.root) else {
        return false;
    };
    let Some(pid_atomo) = conexao
        .intern_atom(true, b"_NET_WM_PID")
        .ok()
        .and_then(|c| c.reply().ok())
        .map(|r| r.atom)
    else {
        return false;
    };
    let eu = std::process::id();
    // O gerenciador de janelas põe a nossa dentro de uma moldura: procura até 3 níveis
    let mut filhos = Vec::new();
    let mut nivel = vec![raiz];
    for _ in 0..3 {
        let mut proximo = Vec::new();
        for pai in nivel {
            if let Some(r) = conexao.query_tree(pai).ok().and_then(|c| c.reply().ok()) {
                proximo.extend(r.children);
            }
        }
        filhos.extend(proximo.iter().copied());
        nivel = proximo;
    }
    let mut feito = false;
    for janela in filhos {
        let pid = conexao
            .get_property(false, janela, pid_atomo, AtomEnum::CARDINAL, 0, 1)
            .ok()
            .and_then(|c| c.reply().ok())
            .and_then(|r| r.value32().and_then(|mut v| v.next()));
        if pid != Some(eu) {
            continue;
        }
        let mut dicas = WmSizeHints::get_normal_hints(&conexao, janela)
            .ok()
            .and_then(|c| c.reply().ok())
            .flatten()
            .unwrap_or_default();
        // Só regrava se a posição das dicas estiver errada
        if matches!(dicas.position, Some((WmSizeHintsSpecification::ProgramSpecified, px, py)) if (px, py) == (x, y))
        {
            feito = true;
            continue;
        }
        dicas.position = Some((WmSizeHintsSpecification::ProgramSpecified, x, y));
        feito |= dicas.set_normal_hints(&conexao, janela).is_ok();
    }
    let _ = conexao.flush();
    feito
}

#[cfg(not(target_os = "linux"))]
pub fn dicas_x11(_x: i32, _y: i32) -> bool {
    false
}

#[cfg(not(target_os = "linux"))]
pub fn area_x11() -> Option<(i32, i32, u32, u32)> {
    None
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

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn centro_da_area() {
        assert_eq!(centro((0, 0, 1920, 1080), (1200, 800)), (360, 140));
        assert_eq!(centro((1920, 30, 2560, 1410), (1200, 800)), (2600, 335));
        // Janela maior que a tela: o canto, nunca negativo
        assert_eq!(centro((0, 0, 1024, 600), (1200, 800)), (0, 0));
    }
}
