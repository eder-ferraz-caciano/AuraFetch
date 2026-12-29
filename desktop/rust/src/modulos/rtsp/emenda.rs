//! A emenda do H.265 quando falta quadro: as diferenças seguintes passam a se apoiar na
//! última imagem boa, e não numa referência que nunca chegou.
//!
//! Sem o keyframe (ou depois de um buraco), o decodificador inventa a referência que falta:
//! um quadro CINZA, sobre o qual só aparece o que se mexe. O quadro P aponta a referência
//! pela distância no número do quadro (POC): renumerando os que vêm depois do buraco em
//! sequência com o último que chegou, "o anterior" volta a existir. O que mudou durante o
//! buraco fica com resto até o próximo keyframe, que zera a conta.
//!
//! Portado de `shared/src/emenda.rs` do projeto myopsee (https://github.com/e-rust/myopsee,
//! commit ddfc83e), Copyright (c) 2026 Eduardo, licença MIT (texto completo no arquivo
//! NOTICE). Mudanças do AuraFetch: trabalha com o começo do NAL (o primeiro pedaço do RTP
//! basta) e usa a distância escrita no slice, para não confundir com buraco a câmera que
//! pula números sem perder quadro.

use std::collections::HashMap;

use super::h265::{self, Bits, Pps, Sps};

// #region Tipos
/// O começo do cabeçalho de um slice.
struct Slice {
    primeiro: bool,
    /// O POC (lsb) e onde ele está, em bits do RBSP sem o cabeçalho do NAL. None =
    /// continuação de slice, que não o traz.
    poc: Option<(u32, usize)>,
    /// A distância até a referência anterior mais próxima.
    distancia: Option<u32>,
}

/// O estado da emenda de um vídeo.
#[derive(Default)]
pub struct Emenda {
    sps: Option<Sps>,
    pps: HashMap<u32, Pps>,
    /// O POC do último quadro, como veio.
    ultimo: Option<u32>,
    /// Quanto se soma ao POC que vem.
    soma: u32,
    /// A distância normal entre dois quadros seguidos.
    passo: Option<u32>,
    emendas: u64,
}
// #endregion

// #region Emenda
impl Emenda {
    // Quantos buracos foram emendados
    pub fn emendas(&self) -> u64 {
        self.emendas
    }

    // Passa um NAL (inteiro, ou só o começo dele): Some = o NAL renumerado
    pub fn passar(&mut self, nal: &[u8]) -> Option<Vec<u8>> {
        match h265::tipo(nal) {
            0..=31 => self.slice(nal),
            33 => {
                self.sps = h265::ler_sps(nal);
                None
            }
            34 => {
                if let Some((id, p)) = h265::ler_pps(nal) {
                    self.pps.insert(id, p);
                }
                None
            }
            _ => None,
        }
    }

    // Lê o cabeçalho do slice até o POC e as referências
    fn cabecalho(&self, nal: &[u8], sps: &Sps) -> Option<Slice> {
        // O começo basta: o que interessa está nos primeiros bytes
        let rbsp = h265::sem_escape(nal.get(2..nal.len().min(96))?);
        let mut r = Bits::new(&rbsp);
        let primeiro = r.bit()? == 1;
        if (16..=23).contains(&h265::tipo(nal)) {
            r.bit()?;
        }
        let pps = self.pps.get(&r.ue()?)?;
        if !primeiro {
            let dependente = pps.dependentes && r.bit()? == 1;
            r.pular(sps.endereco_bits as usize)?;
            if dependente {
                return Some(Slice {
                    primeiro,
                    poc: None,
                    distancia: None,
                });
            }
        }
        r.pular(pps.extras as usize)?;
        r.ue()?; // tipo do slice
        if pps.saida {
            r.bit()?;
        }
        if sps.planos_separados {
            r.pular(2)?;
        }
        let onde = r.pos;
        let poc = r.bits(sps.poc_bits)?;
        Some(Slice {
            primeiro,
            poc: Some((poc, onde)),
            distancia: distancia(&mut r, sps),
        })
    }

    // Acompanha o POC; Some = o NAL renumerado
    fn slice(&mut self, nal: &[u8]) -> Option<Vec<u8>> {
        let tipo = h265::tipo(nal);
        // IDR: a conta recomeça
        if tipo == 19 || tipo == 20 {
            self.ultimo = Some(0);
            self.soma = 0;
            return None;
        }
        let sps = self.sps.as_ref().filter(|s| !s.reordena)?;
        let s = self.cabecalho(nal, sps)?;
        let (poc, onde) = s.poc?;
        let poc_bits = sps.poc_bits;
        let mascara = (1u32 << poc_bits) - 1;
        // BLA e CRA também se decodificam sozinhos
        if (16..=23).contains(&tipo) {
            self.ultimo = Some(poc);
            self.soma = 0;
            return None;
        }
        if s.primeiro {
            // Antes do primeiro keyframe não há imagem em que se apoiar
            let ultimo = self.ultimo?;
            let andou = poc.wrapping_sub(ultimo) & mascara;
            let candidato = s.distancia.map_or(andou, |d| d.min(andou)).max(1);
            let passo = self
                .passo
                .map_or(candidato, |p| if andou == 0 { p } else { p.min(candidato) });
            self.passo = Some(passo);
            // Sem buraco: é o quadro seguinte, ou a referência dele é o último que chegou
            if andou != passo && Some(andou) != s.distancia {
                self.soma = ultimo
                    .wrapping_add(self.soma)
                    .wrapping_add(s.distancia.unwrap_or(passo))
                    .wrapping_sub(poc)
                    & mascara;
                self.emendas += 1;
            }
            self.ultimo = Some(poc);
        }
        if self.soma == 0 {
            return None;
        }
        Some(renumerar(
            nal,
            onde,
            poc_bits,
            poc.wrapping_add(self.soma) & mascara,
        ))
    }
}

// Lê no slice, logo depois do POC, a distância até a referência anterior mais próxima
fn distancia(r: &mut Bits, sps: &Sps) -> Option<u32> {
    let conjuntos = sps.conjuntos.as_ref()?;
    if r.bit()? == 0 {
        return h265::ler_conjunto(r, conjuntos, true)?.distancia();
    }
    let n = conjuntos.len() as u32;
    let indice = if n > 1 {
        r.bits(32 - (n - 1).leading_zeros())?
    } else {
        0
    };
    conjuntos.get(indice as usize)?.distancia()
}

// Troca o POC no NAL. Só o começo é reescrito: o primeiro byte diferente de zero
// depois do POC corta a contagem do escape, e o resto segue como veio (o NAL pode ser só um pedaço)
fn renumerar(nal: &[u8], onde: usize, bits: u32, valor: u32) -> Vec<u8> {
    let precisa = (onde + bits as usize).div_ceil(8);
    let (mut zeros, mut lidos, mut corte) = (0, 0, nal.len());
    for (i, &b) in nal.iter().enumerate().skip(2) {
        if zeros >= 2 && b == 3 {
            zeros = 0;
            continue;
        }
        zeros = if b == 0 { zeros + 1 } else { 0 };
        lidos += 1;
        if lidos > precisa && b != 0 {
            corte = i + 1;
            break;
        }
    }
    let mut rbsp = h265::sem_escape(&nal[2..corte]);
    for i in 0..bits as usize {
        let (byte, bit) = ((onde + i) / 8, 7 - (onde + i) % 8);
        let v = ((valor >> (bits as usize - 1 - i)) & 1) as u8;
        rbsp[byte] = (rbsp[byte] & !(1 << bit)) | (v << bit);
    }
    let mut novo = Vec::with_capacity(nal.len() + 8);
    novo.extend_from_slice(&nal[..2]);
    h265::com_escape(&rbsp, &mut novo);
    novo.extend_from_slice(&nal[corte..]);
    novo
}
// #endregion

#[cfg(test)]
mod testes {
    use super::*;

    // Uma emenda com SPS e PPS já lidos: POC de 8 bits e a referência a 1 de distância
    fn emenda() -> Emenda {
        let mut e = Emenda {
            sps: Some(Sps {
                poc_bits: 8,
                endereco_bits: 4,
                ..Default::default()
            }),
            ..Default::default()
        };
        e.pps.insert(0, Pps::default());
        e
    }

    const IDR: [u8; 4] = [19 << 1, 1, 0xAF, 0x11];

    // Um P de um slice só: primeiro=1, pps=ue(0), tipo=ue(1), POC de 8 bits
    fn p(poc: u8) -> Vec<u8> {
        let v = (0b11_010u32 << 27) | ((poc as u32) << 19) | 0x5A5A;
        let mut d = vec![1 << 1, 1];
        let mut rbsp = v.to_be_bytes().to_vec();
        rbsp.extend([0, 0, 1, 0x80]);
        h265::com_escape(&rbsp, &mut d);
        d
    }

    // Passa o quadro e devolve o POC com que ele sai
    fn passa(e: &mut Emenda, d: &[u8]) -> u32 {
        let r = e.passar(d).unwrap_or_else(|| d.to_vec());
        e.cabecalho(&r, e.sps.as_ref().unwrap())
            .unwrap()
            .poc
            .unwrap()
            .0
    }

    #[test]
    fn sequencia_inteira_nao_muda() {
        let mut e = emenda();
        e.passar(&IDR);
        for i in 1..600u32 {
            assert!(e.passar(&p(i as u8)).is_none(), "quadro {i}");
        }
        assert_eq!(e.emendas(), 0);
    }

    #[test]
    fn keyframe_perdido_continua_do_ultimo_quadro() {
        let mut e = emenda();
        e.passar(&IDR);
        for i in 1..=47 {
            assert_eq!(passa(&mut e, &p(i)), i as u32);
        }
        // O IDR se perdeu: o POC recomeça sem ele
        assert_eq!(passa(&mut e, &p(1)), 48);
        assert_eq!(passa(&mut e, &p(2)), 49);
        assert_eq!(e.emendas(), 1);
        e.passar(&IDR);
        assert_eq!(passa(&mut e, &p(1)), 1, "o keyframe zera a conta");
    }

    #[test]
    fn quadros_perdidos_no_meio_tambem_emendam() {
        let mut e = emenda();
        e.passar(&IDR);
        passa(&mut e, &p(1));
        assert_eq!(passa(&mut e, &p(9)), 2);
        assert_eq!(passa(&mut e, &p(12)), 3);
        assert_eq!(passa(&mut e, &p(13)), 4);
        assert_eq!(e.emendas(), 2);
    }

    // Renumerado para N, o quadro sai igual ao N de verdade, para todo par de números (o
    // escape muda quando o POC cria ou desfaz zeros)
    #[test]
    fn so_o_poc_muda_no_nal() {
        for de in 0..=255u8 {
            for para in 0..=255u8 {
                let novo = renumerar(&p(de), 5, 8, para as u32);
                assert_eq!(
                    h265::sem_escape(&novo),
                    h265::sem_escape(&p(para)),
                    "{de} → {para}"
                );
                assert!(!novo.windows(3).any(|j| j[0] == 0 && j[1] == 0 && j[2] < 3));
            }
        }
    }

    #[test]
    fn sem_keyframe_ou_com_quadro_b_nao_mexe() {
        let mut e = emenda();
        assert!(e.passar(&p(9)).is_none());
        e.sps.as_mut().unwrap().reordena = true;
        e.passar(&IDR);
        assert!(e.passar(&p(9)).is_none());
    }
}
