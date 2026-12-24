//! Vigia do vídeo ao vivo: olha a posição do player a cada segundo. O "✔ Ao vivo" só vale
//! com o vídeo andando; parado por alguns segundos (a câmera cortou o fluxo, o player
//! travou no primeiro quadro), o vídeo é reconectado.

// #region Tipos
/// O que o vigia concluiu desta olhada.
#[derive(Debug, PartialEq, Eq)]
pub enum Veredito {
    /// Nada novo (ainda conferindo, ou já confirmado e andando).
    Esperando,
    /// O vídeo andou o bastante: mostrar o "✔ Ao vivo" (uma vez).
    Andando,
    /// O vídeo não anda há `OLHADAS_PARADO` olhadas: reconectar.
    Parou,
}

/// O estado do vigia de um vídeo.
#[derive(Default)]
pub struct Vigia {
    inicio: f64,
    ultima: f64,
    parado: u32,
    confirmado: bool,
    /// Reconexões feitas para este Ver ao vivo.
    pub reconexoes: u32,
}

/// Olhadas seguidas (1 por segundo) sem andar para dar o vídeo como parado.
pub const OLHADAS_PARADO: u32 = 4;
/// Quanto o vídeo precisa andar (s) desde a primeira imagem para o "✔".
const ANDOU: f64 = 1.0;
/// Menos que isso entre duas olhadas não conta como andar.
const PASSO: f64 = 0.05;
// #endregion

// #region Vigia
impl Vigia {
    // Começa a vigiar a partir da posição da primeira imagem
    pub fn comecar(&mut self, posicao: f64) {
        self.inicio = posicao;
        self.ultima = posicao;
        self.parado = 0;
        self.confirmado = false;
    }

    // Uma olhada: a posição agora e se o player diz que está tocando
    pub fn observar(&mut self, posicao: f64, tocando: bool) -> Veredito {
        if !tocando || posicao < self.ultima + PASSO {
            self.parado += 1;
            return if self.parado >= OLHADAS_PARADO {
                self.parado = 0;
                Veredito::Parou
            } else {
                Veredito::Esperando
            };
        }
        self.parado = 0;
        self.ultima = posicao;
        if !self.confirmado && posicao - self.inicio >= ANDOU {
            self.confirmado = true;
            return Veredito::Andando;
        }
        Veredito::Esperando
    }
}
// #endregion

#[cfg(test)]
mod testes {
    use super::*;

    // O vídeo andando confirma uma vez só
    #[test]
    fn andando_confirma_uma_vez() {
        let mut v = Vigia::default();
        v.comecar(0.4);
        assert_eq!(v.observar(0.9, true), Veredito::Esperando);
        assert_eq!(v.observar(1.5, true), Veredito::Andando);
        assert_eq!(v.observar(2.5, true), Veredito::Esperando);
    }

    // O caso do relatório: preso em 0,405 s com playing falso nunca vira "✔", vira reconexão
    #[test]
    fn preso_no_primeiro_quadro_reconecta() {
        let mut v = Vigia::default();
        v.comecar(0.405);
        for _ in 1..OLHADAS_PARADO {
            assert_eq!(v.observar(0.405, false), Veredito::Esperando);
        }
        assert_eq!(v.observar(0.405, false), Veredito::Parou);
    }

    // Tocando mas sem posição nova também é parado
    #[test]
    fn posicao_parada_com_playing_reconecta() {
        let mut v = Vigia::default();
        v.comecar(0.0);
        assert_eq!(v.observar(2.0, true), Veredito::Andando);
        for _ in 1..OLHADAS_PARADO {
            assert_eq!(v.observar(2.0, true), Veredito::Esperando);
        }
        assert_eq!(v.observar(2.01, true), Veredito::Parou);
    }

    // Uma olhada parada no meio não derruba o vídeo
    #[test]
    fn soluco_curto_nao_reconecta() {
        let mut v = Vigia::default();
        v.comecar(0.0);
        assert_eq!(v.observar(0.0, true), Veredito::Esperando);
        assert_eq!(v.observar(0.0, true), Veredito::Esperando);
        assert_eq!(v.observar(1.2, true), Veredito::Andando);
        assert_eq!(v.observar(1.2, true), Veredito::Esperando);
        assert_eq!(v.observar(2.0, true), Veredito::Esperando);
    }
}
