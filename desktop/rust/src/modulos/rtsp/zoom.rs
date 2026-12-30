//! Zoom digital: o player fica maior que o quadro visível (que recorta) e é deslocado para
//! mostrar a parte escolhida. Sem tela, para testar a conta.

// #region Enquadramento
/// Posição e tamanho do player dentro do quadro.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Enquadramento {
    pub esquerda: f64,
    pub topo: f64,
    pub largura: f64,
    pub altura: f64,
}

// O player ampliado `zoom` vezes, deslocado por `px`/`py` (-1 = borda esquerda/de cima, 1 = a
// outra). `imagem` é o tamanho do vídeo: as faixas pretas em volta dele ficam fora do quadro
pub fn enquadrar(
    (largura, altura): (f64, f64),
    imagem: Option<(u32, u32)>,
    zoom: f64,
    px: f64,
    py: f64,
) -> Enquadramento {
    let zoom = zoom.clamp(1.0, 8.0);
    let (w, h) = (largura * zoom, altura * zoom);
    let (iw, ih) = match imagem {
        Some((iw, ih)) if iw > 0 && ih > 0 => {
            let escala = (w / f64::from(iw)).min(h / f64::from(ih));
            (f64::from(iw) * escala, f64::from(ih) * escala)
        }
        _ => (w, h),
    };
    // Do centro, anda só até a borda da imagem (nada, se ela cabe inteira)
    let deslocar = |player: f64, quadro: f64, imagem: f64, pan: f64| {
        -(player - quadro) / 2.0 - (imagem - quadro).max(0.0) / 2.0 * pan.clamp(-1.0, 1.0)
    };
    Enquadramento {
        esquerda: deslocar(w, largura, iw, px),
        topo: deslocar(h, altura, ih, py),
        largura: w,
        altura: h,
    }
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn sem_zoom_ocupa_o_quadro() {
        assert_eq!(
            enquadrar((640.0, 360.0), None, 1.0, 0.7, -0.3),
            Enquadramento {
                esquerda: 0.0,
                topo: 0.0,
                largura: 640.0,
                altura: 360.0
            }
        );
    }

    #[test]
    fn zoom_centraliza_e_vai_as_bordas() {
        let meio = enquadrar((100.0, 50.0), None, 2.0, 0.0, 0.0);
        assert_eq!(
            (meio.esquerda, meio.topo, meio.largura),
            (-50.0, -25.0, 200.0)
        );
        assert_eq!(enquadrar((100.0, 50.0), None, 2.0, -1.0, 1.0).esquerda, 0.0);
        assert_eq!(enquadrar((100.0, 50.0), None, 2.0, 1.0, 1.0).topo, -50.0);
    }

    // Vídeo mais estreito que o quadro: o pan para na borda da imagem, não na faixa preta
    #[test]
    fn zoom_para_na_borda_da_imagem() {
        // 100×100 num quadro 200×100: em 4x a imagem tem 400 de largura, com 200 de faixa
        let quadro = |px| enquadrar((200.0, 100.0), Some((100, 100)), 4.0, px, 0.0).esquerda;
        assert_eq!((quadro(-1.0), quadro(1.0)), (-200.0, -400.0));
        // Em 1,5x ela ainda cabe: fica no centro
        let cabe = |px| enquadrar((200.0, 100.0), Some((100, 100)), 1.5, px, 0.0).esquerda;
        assert_eq!((cabe(-1.0), cabe(1.0)), (-50.0, -50.0));
    }
}
// #endregion
