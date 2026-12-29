//! A emenda do H.265 nos pacotes RTP, a caminho do player: junta os pacotes de um quadro,
//! descarta o quadro que chegou pela metade (meio quadro também vira cinza ou borrão) e
//! renumera os seguintes com a [`Emenda`]. Os pacotes saem em sequência, sem buraco, para o
//! player não esperar pelo que não vem.
//!
//! A leitura de AP e FU (RFC 7798) segue `shared/src/depk/h265.rs` do projeto myopsee
//! (https://github.com/e-rust/myopsee, commit ddfc83e), Copyright (c) 2026 Eduardo, licença
//! MIT (texto completo no arquivo NOTICE). Aqui os pacotes não viram quadro solto: só o
//! começo do slice muda, dentro do próprio pacote.

use super::emenda::Emenda;
use super::h265;

const AP: u8 = 48;
const FU: u8 = 49;
/// Um quadro maior que isto é lixo na conexão, não vídeo.
const MAIOR_QUADRO: usize = 16 * 1024 * 1024;
/// O maior pacote que cabe num quadro interleaved.
const MAIOR_PACOTE: usize = 65535;

// #region Tipos
/// O que se lê do cabeçalho de um pacote RTP.
struct Cabecalho {
    marcador: bool,
    sequencia: u16,
    tempo: u32,
    fonte: u32,
    /// Onde começa e onde termina o conteúdo (sem o enchimento do fim).
    inicio: usize,
    fim: usize,
}

/// O fluxo de vídeo de uma câmera passando pela emenda.
#[derive(Default)]
pub struct FluxoH265 {
    emenda: Emenda,
    /// Os pacotes do quadro que está chegando, com o começo e o fim do conteúdo.
    quadro: Vec<(Vec<u8>, usize, usize)>,
    bytes: usize,
    tempo: u32,
    fonte: Option<u32>,
    /// O número do último pacote que chegou da câmera.
    ultimo: Option<u16>,
    /// Falta um pedaço do quadro que está chegando.
    furado: bool,
    /// O número do próximo pacote para o player.
    saida: Option<u16>,
    descartados: u64,
}
// #endregion

// #region Fluxo
impl FluxoH265 {
    // Começa com os parâmetros (VPS, SPS, PPS) que vieram no SDP, se vieram
    pub fn novo(parametros: &[Vec<u8>]) -> Self {
        let mut fluxo = Self::default();
        for nal in parametros {
            fluxo.emenda.passar(nal);
        }
        fluxo
    }

    // Quantos buracos foram emendados e quantos quadros pela metade ficaram de fora
    pub fn contas(&self) -> (u64, u64) {
        (self.emenda.emendas(), self.descartados)
    }

    // Recebe um pacote da câmera e devolve os que já podem ir para o player
    pub fn receber(&mut self, pacote: Vec<u8>) -> Vec<Vec<u8>> {
        // O que não é RTP segue como veio
        let Some(c) = ler_cabecalho(&pacote) else {
            return vec![pacote];
        };
        let mut prontos = Vec::new();
        if self.fonte != Some(c.fonte) {
            // Outra fonte: a numeração dela não tem a ver com a anterior
            prontos = self.fechar();
            self.fonte = Some(c.fonte);
            self.ultimo = None;
        }
        self.saida.get_or_insert(c.sequencia);
        let faltou = match self.ultimo.map(|u| c.sequencia.wrapping_sub(u)) {
            Some(0) => return prontos, // repetido
            Some(n) => n != 1,
            None => false,
        };
        self.ultimo = Some(c.sequencia);
        let outro_quadro = self.quadro.is_empty() || c.tempo != self.tempo;
        if !self.quadro.is_empty() && outro_quadro {
            // Sem marcador no fim, o que falta pode ser do quadro anterior
            self.furado |= faltou;
            prontos.extend(self.fechar());
        }
        if outro_quadro {
            // Resto de um quadro já fechado, ou começo que se perdeu
            self.furado = faltou && !comeca_quadro(&pacote[c.inicio..c.fim]);
        } else {
            self.furado |= faltou;
        }
        self.tempo = c.tempo;
        self.bytes += pacote.len();
        self.quadro.push((pacote, c.inicio, c.fim));
        if self.bytes > MAIOR_QUADRO {
            self.furado = true;
        }
        if c.marcador || self.bytes > MAIOR_QUADRO {
            prontos.extend(self.fechar());
        }
        prontos
    }

    // Fecha o quadro: pela metade, fica de fora; inteiro, passa pela emenda
    fn fechar(&mut self) -> Vec<Vec<u8>> {
        let quadro = std::mem::take(&mut self.quadro);
        self.bytes = 0;
        if std::mem::take(&mut self.furado) {
            self.descartados += 1;
            return Vec::new();
        }
        let mut prontos = Vec::with_capacity(quadro.len());
        for (pacote, inicio, fim) in quadro {
            let mut pacote = self.emendar(pacote, inicio, fim);
            let numero = self.saida.unwrap_or(0);
            pacote[2..4].copy_from_slice(&numero.to_be_bytes());
            self.saida = Some(numero.wrapping_add(1));
            prontos.push(pacote);
        }
        prontos
    }

    // Passa os NALs do pacote pela emenda e troca os renumerados
    fn emendar(&mut self, pacote: Vec<u8>, inicio: usize, fim: usize) -> Vec<u8> {
        let conteudo = &pacote[inicio..fim];
        let novo = match h265::tipo(conteudo) {
            _ if conteudo.len() < 3 => None,
            0..=47 => self.emenda.passar(conteudo),
            AP => self.emendar_ap(conteudo),
            // Só o primeiro pedaço traz o cabeçalho do slice
            FU if conteudo[2] & 0x80 != 0 => {
                let mut nal = vec![
                    (conteudo[0] & 0x81) | ((conteudo[2] & 0x3F) << 1),
                    conteudo[1],
                ];
                nal.extend_from_slice(&conteudo[3..]);
                self.emenda.passar(&nal).map(|n| {
                    let mut fu = conteudo[..3].to_vec();
                    fu.extend_from_slice(&n[2..]);
                    fu
                })
            }
            _ => None,
        };
        match novo {
            Some(novo) if inicio + novo.len() + pacote.len() - fim <= MAIOR_PACOTE => {
                let mut trocado = pacote[..inicio].to_vec();
                trocado.extend_from_slice(&novo);
                trocado.extend_from_slice(&pacote[fim..]);
                trocado
            }
            _ => pacote,
        }
    }

    // Um AP: vários NALs, cada um com o tamanho na frente
    fn emendar_ap(&mut self, conteudo: &[u8]) -> Option<Vec<u8>> {
        let mut novo = conteudo[..2].to_vec();
        let mut mudou = false;
        for nal in nals_do_ap(conteudo) {
            let trocado = self.emenda.passar(nal);
            mudou |= trocado.is_some();
            let nal = trocado.as_deref().unwrap_or(nal);
            novo.extend_from_slice(&u16::try_from(nal.len()).ok()?.to_be_bytes());
            novo.extend_from_slice(nal);
        }
        mudou.then_some(novo)
    }
}
// #endregion

// #region Leitura
// Lê o cabeçalho RTP (com CSRC, extensão e enchimento); None se não for RTP com conteúdo
fn ler_cabecalho(p: &[u8]) -> Option<Cabecalho> {
    if p.len() < 12 || p[0] >> 6 != 2 {
        return None;
    }
    let mut inicio = 12 + 4 * (p[0] & 0x0F) as usize;
    if p[0] & 0x10 != 0 {
        let palavras = u16::from_be_bytes([*p.get(inicio + 2)?, *p.get(inicio + 3)?]);
        inicio += 4 + 4 * palavras as usize;
    }
    let enchimento = if p[0] & 0x20 != 0 {
        *p.last()? as usize
    } else {
        0
    };
    let fim = p.len().checked_sub(enchimento)?;
    if inicio >= fim {
        return None;
    }
    Some(Cabecalho {
        marcador: p[1] & 0x80 != 0,
        sequencia: u16::from_be_bytes([p[2], p[3]]),
        tempo: u32::from_be_bytes([p[4], p[5], p[6], p[7]]),
        fonte: u32::from_be_bytes([p[8], p[9], p[10], p[11]]),
        inicio,
        fim,
    })
}

// Os NALs de um AP (para no primeiro tamanho que não couber)
fn nals_do_ap(conteudo: &[u8]) -> Vec<&[u8]> {
    let mut nals = Vec::new();
    let mut resto = conteudo.get(2..).unwrap_or_default();
    while resto.len() > 2 {
        let n = u16::from_be_bytes([resto[0], resto[1]]) as usize;
        let Some(nal) = resto.get(2..2 + n) else {
            break;
        };
        if !nal.is_empty() {
            nals.push(nal);
        }
        resto = &resto[2 + n..];
    }
    nals
}

// Diz se o conteúdo começa um quadro: parâmetros ou o primeiro slice
fn comeca_quadro(conteudo: &[u8]) -> bool {
    let nal_comeca = |nal: &[u8]| match h265::tipo(nal) {
        0..=31 => nal.get(2).is_some_and(|b| b & 0x80 != 0),
        t => (32..=35).contains(&t) || t == 39,
    };
    match h265::tipo(conteudo) {
        AP => nals_do_ap(conteudo).first().is_some_and(|n| nal_comeca(n)),
        FU => {
            let Some(&cabeca) = conteudo.get(2) else {
                return false;
            };
            let slice = cabeca & 0x3F <= 31;
            cabeca & 0x80 != 0 && (!slice || conteudo.get(3).is_some_and(|b| b & 0x80 != 0))
        }
        _ => nal_comeca(conteudo),
    }
}
// #endregion

#[cfg(test)]
mod testes {
    use super::*;

    // Um pacote RTP de vídeo (payload 96)
    fn rtp(sequencia: u16, tempo: u32, marcador: bool, conteudo: &[u8]) -> Vec<u8> {
        let mut p = vec![0x80, 96 | if marcador { 0x80 } else { 0 }];
        p.extend_from_slice(&sequencia.to_be_bytes());
        p.extend_from_slice(&tempo.to_be_bytes());
        p.extend_from_slice(&[1, 2, 3, 4]);
        p.extend_from_slice(conteudo);
        p
    }

    // Os números de sequência do que saiu
    fn numeros(pacotes: &[Vec<u8>]) -> Vec<u16> {
        pacotes
            .iter()
            .map(|p| u16::from_be_bytes([p[2], p[3]]))
            .collect()
    }

    // Um FU de slice comum: pedaço do começo, do meio ou do fim
    fn fu(comeco: bool, fim: bool) -> Vec<u8> {
        let marca = if comeco { 0x80 } else { 0 } | if fim { 0x40 } else { 0 };
        vec![FU << 1, 1, marca | 1, 0xD0, 7, 7]
    }

    // O quadro que perdeu um pedaço fica de fora e a numeração de saída não tem buraco,
    // inclusive na volta do contador de 16 bits
    #[test]
    fn quadro_pela_metade_fica_de_fora() {
        let mut f = FluxoH265::default();
        let mut fora = Vec::new();
        fora.extend(f.receber(rtp(65534, 1, false, &fu(true, false))));
        assert!(fora.is_empty(), "espera o quadro inteiro");
        fora.extend(f.receber(rtp(65535, 1, true, &fu(false, true))));
        // Do segundo quadro falta o meio (o pacote 1)
        fora.extend(f.receber(rtp(0, 2, false, &fu(true, false))));
        fora.extend(f.receber(rtp(2, 2, true, &fu(false, true))));
        fora.extend(f.receber(rtp(3, 3, true, &fu(true, true))));
        assert_eq!(numeros(&fora), [65534, 65535, 0]);
        assert_eq!(f.contas().1, 1);
    }

    // Perdido o começo do quadro (ou o fim do anterior sem marcador), só ele sai; o quadro
    // inteiro perdido não derruba o vizinho
    #[test]
    fn perda_na_fronteira_dos_quadros() {
        let mut f = FluxoH265::default();
        assert_eq!(f.receber(rtp(1, 1, true, &fu(true, true))).len(), 1);
        // Falta o pacote 2, o começo do quadro 2
        assert!(f.receber(rtp(3, 2, true, &fu(false, true))).is_empty());
        // Faltam os pacotes 4 a 6, um quadro inteiro
        assert_eq!(f.receber(rtp(7, 4, true, &fu(true, true))).len(), 1);
        // Sem marcador: o pacote 9 (fim do quadro 5) se perdeu
        assert!(f.receber(rtp(8, 5, false, &fu(true, false))).is_empty());
        assert_eq!(f.receber(rtp(10, 6, true, &fu(true, true))).len(), 1);
        assert_eq!(f.contas().1, 2);
    }

    // Pacote curto, sem conteúdo, com extensão ou AP quebrados: nada entra em pânico
    #[test]
    fn pacotes_quebrados_nao_derrubam() {
        let mut f = FluxoH265::default();
        for n in 0..40usize {
            for b in [0x80u8, 0x90, 0xA0, 0xBF, 0x00, 0xFF] {
                for t in [0u8, 1, 19, 33, 34, AP, FU] {
                    let mut p = vec![b; n];
                    if n > 12 {
                        p[12] = t << 1;
                    }
                    f.receber(p);
                }
            }
        }
    }
}
