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

// O player ampliado `zoom` vezes, deslocado por `px`/`py` (-1 = borda esquerda/de cima, 1 = a outra)
pub fn enquadrar(largura: f64, altura: f64, zoom: f64, px: f64, py: f64) -> Enquadramento {
    let zoom = zoom.clamp(1.0, 8.0);
    let (w, h) = (largura * zoom, altura * zoom);
    let (sobra_x, sobra_y) = (w - largura, h - altura);
    Enquadramento {
        esquerda: -sobra_x * (px.clamp(-1.0, 1.0) + 1.0) / 2.0,
        topo: -sobra_y * (py.clamp(-1.0, 1.0) + 1.0) / 2.0,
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
            enquadrar(640.0, 360.0, 1.0, 0.7, -0.3),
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
        let meio = enquadrar(100.0, 50.0, 2.0, 0.0, 0.0);
        assert_eq!(
            (meio.esquerda, meio.topo, meio.largura),
            (-50.0, -25.0, 200.0)
        );
        assert_eq!(enquadrar(100.0, 50.0, 2.0, -1.0, 1.0).esquerda, 0.0);
        assert_eq!(enquadrar(100.0, 50.0, 2.0, 1.0, 1.0).topo, -50.0);
    }
}
// #endregion
