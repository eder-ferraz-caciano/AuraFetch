//! Leitura do H.265 que a emenda precisa: tipo do NAL, SPS e PPS até o POC e os conjuntos de
//! referência (RPS).
//!
//! Portado de `shared/src/h26x.rs` do projeto myopsee (https://github.com/e-rust/myopsee,
//! commit ddfc83e), Copyright (c) 2026 Eduardo, licença MIT (texto completo no arquivo
//! NOTICE). Mudanças do AuraFetch: só o H.265, e a leitura dos RPS do SPS e do slice.

// #region Tipos
/// O que o cabeçalho de um slice precisa do SPS.
#[derive(Clone, Debug, Default)]
pub struct Sps {
    pub planos_separados: bool,
    pub poc_bits: u32,
    /// Quadros fora da ordem de exibição (B de verdade).
    pub reordena: bool,
    /// Bits do endereço de um slice que não é o primeiro do quadro.
    pub endereco_bits: u32,
    /// Os conjuntos de referência do SPS; None quando não deu para ler.
    pub conjuntos: Option<Vec<Conjunto>>,
}

/// O que o cabeçalho de um slice precisa do PPS.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pps {
    pub dependentes: bool,
    pub saida: bool,
    pub extras: u32,
}

/// Um conjunto de referências: a distância de POC de cada uma e se o quadro a usa.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Conjunto {
    pub antes: Vec<(i32, bool)>,
    pub depois: Vec<(i32, bool)>,
}

impl Conjunto {
    // A distância até a referência anterior mais próxima que o quadro usa
    pub fn distancia(&self) -> Option<u32> {
        self.antes
            .iter()
            .filter(|(_, usada)| *usada)
            .map(|(d, _)| d.unsigned_abs())
            .min()
    }
}
// #endregion

// #region Bits
/// Leitor de bits do RBSP: tudo devolve None no fim dos dados.
pub struct Bits<'a> {
    dados: &'a [u8],
    pub pos: usize,
}

impl<'a> Bits<'a> {
    // Começa no primeiro bit
    pub fn new(dados: &'a [u8]) -> Self {
        Self { dados, pos: 0 }
    }

    // Um bit
    pub fn bit(&mut self) -> Option<u32> {
        let byte = *self.dados.get(self.pos / 8)?;
        let v = (byte >> (7 - (self.pos % 8))) & 1;
        self.pos += 1;
        Some(v as u32)
    }

    // `n` bits (até 32)
    pub fn bits(&mut self, n: u32) -> Option<u32> {
        let mut v = 0;
        for _ in 0..n {
            v = (v << 1) | self.bit()?;
        }
        Some(v)
    }

    // Pula `n` bits
    pub fn pular(&mut self, n: usize) -> Option<()> {
        if self.pos + n > self.dados.len() * 8 {
            return None;
        }
        self.pos += n;
        Some(())
    }

    // Exp-Golomb sem sinal
    pub fn ue(&mut self) -> Option<u32> {
        let mut zeros = 0;
        while self.bit()? == 0 {
            zeros += 1;
            if zeros > 31 {
                return None;
            }
        }
        Some((1u32 << zeros) - 1 + self.bits(zeros)?)
    }
}
// #endregion

// #region NAL
// O tipo do NAL (0 a 63)
pub fn tipo(nal: &[u8]) -> u8 {
    nal.first().map_or(0, |b| (b >> 1) & 0x3F)
}

// Tira os bytes de prevenção de emulação (00 00 03 → 00 00)
pub fn sem_escape(nal: &[u8]) -> Vec<u8> {
    let mut fora = Vec::with_capacity(nal.len());
    let mut zeros = 0;
    for &b in nal {
        if zeros >= 2 && b == 3 {
            zeros = 0;
            continue;
        }
        zeros = if b == 0 { zeros + 1 } else { 0 };
        fora.push(b);
    }
    fora
}

// Põe de volta os bytes de prevenção de emulação
pub fn com_escape(rbsp: &[u8], fora: &mut Vec<u8>) {
    let mut zeros = 0;
    for &b in rbsp {
        if zeros >= 2 && b <= 3 {
            fora.push(3);
            zeros = 0;
        }
        zeros = if b == 0 { zeros + 1 } else { 0 };
        fora.push(b);
    }
}
// #endregion

// #region SPS e PPS
// Lê do PPS o número dele e o que muda no cabeçalho dos slices
pub fn ler_pps(nal: &[u8]) -> Option<(u32, Pps)> {
    let rbsp = sem_escape(nal.get(2..)?);
    let mut r = Bits::new(&rbsp);
    let id = r.ue()?;
    r.ue()?; // sps id
    Some((
        id,
        Pps {
            dependentes: r.bit()? == 1,
            saida: r.bit()? == 1,
            extras: r.bits(3)?,
        },
    ))
}

// Lê do SPS o tamanho do POC, do endereço de slice e os conjuntos de referência
pub fn ler_sps(nal: &[u8]) -> Option<Sps> {
    let rbsp = sem_escape(nal.get(2..)?);
    let mut r = Bits::new(&rbsp);
    r.bits(4)?; // vps id
    let camadas = r.bits(3)?;
    r.bit()?;
    // profile_tier_level: o geral tem 88 bits + level (8)
    r.pular(96)?;
    let mut presentes = Vec::new();
    for _ in 0..camadas {
        presentes.push((r.bit()? == 1, r.bit()? == 1));
    }
    if camadas > 0 {
        r.pular(2 * (8 - camadas as usize))?;
    }
    for (perfil, nivel) in presentes {
        r.pular(if perfil { 88 } else { 0 } + if nivel { 8 } else { 0 })?;
    }
    r.ue()?; // sps id
    let croma = r.ue()?;
    let planos_separados = croma == 3 && r.bit()? == 1;
    let (largura, altura) = (r.ue()?, r.ue()?);
    if r.bit()? == 1 {
        for _ in 0..4 {
            r.ue()?; // corte
        }
    }
    r.ue()?; // bits da luma
    r.ue()?; // bits do croma
    let poc_bits = r.ue()?.checked_add(4)?;
    let todas = r.bit()? == 1;
    let mut reordena = false;
    for _ in if todas { 0 } else { camadas }..=camadas {
        r.ue()?;
        reordena |= r.ue()? > 0;
        r.ue()?;
    }
    let ctb = r.ue()?.checked_add(3)?.checked_add(r.ue()?)?;
    if poc_bits > 16 || !(3..=6).contains(&ctb) {
        return None;
    }
    let ctbs = largura
        .div_ceil(1 << ctb)
        .checked_mul(altura.div_ceil(1 << ctb))?
        .max(1);
    Some(Sps {
        planos_separados,
        poc_bits,
        reordena,
        endereco_bits: 32 - (ctbs - 1).leading_zeros(),
        conjuntos: ler_conjuntos_do_sps(&mut r),
    })
}

// O resto do SPS até os conjuntos de referência
fn ler_conjuntos_do_sps(r: &mut Bits) -> Option<Vec<Conjunto>> {
    for _ in 0..4 {
        r.ue()?; // blocos de transformada
    }
    if r.bit()? == 1 && r.bit()? == 1 {
        pular_listas_de_escala(r)?;
    }
    r.pular(2)?; // amp, sao
    if r.bit()? == 1 {
        r.pular(8)?; // pcm
        r.ue()?;
        r.ue()?;
        r.bit()?;
    }
    let quantos = r.ue()?;
    if quantos > 64 {
        return None;
    }
    let mut conjuntos = Vec::new();
    for _ in 0..quantos {
        let novo = ler_conjunto(r, &conjuntos, false)?;
        conjuntos.push(novo);
    }
    Some(conjuntos)
}

// Pula o scaling_list_data
fn pular_listas_de_escala(r: &mut Bits) -> Option<()> {
    for tamanho in 0..4u32 {
        for _ in (0..6).step_by(if tamanho == 3 { 3 } else { 1 }) {
            if r.bit()? == 0 {
                r.ue()?;
                continue;
            }
            if tamanho > 1 {
                r.ue()?;
            }
            for _ in 0..64.min(1 << (4 + (tamanho << 1))) {
                r.ue()?;
            }
        }
    }
    Some(())
}

// Lê um st_ref_pic_set (H.265 7.3.7); `no_slice` diz se está no cabeçalho do slice
pub fn ler_conjunto(r: &mut Bits, prontos: &[Conjunto], no_slice: bool) -> Option<Conjunto> {
    if !prontos.is_empty() && r.bit()? == 1 {
        let atras = if no_slice { r.ue()? as usize + 1 } else { 1 };
        let base = prontos.get(prontos.len().checked_sub(atras)?)?;
        let negativo = r.bit()? == 1;
        let modulo = i32::try_from(r.ue()?).ok()?.checked_add(1)?;
        if modulo > 1 << 15 {
            return None;
        }
        let soma = if negativo { -modulo } else { modulo };
        // Cada referência da base, e a própria base (distância 0), deslocadas
        let mut novo = Conjunto::default();
        for d in base
            .antes
            .iter()
            .chain(&base.depois)
            .map(|x| x.0)
            .chain([0])
        {
            let usada = r.bit()? == 1;
            if !usada && r.bit()? == 0 {
                continue;
            }
            match d + soma {
                0 => {}
                d if d < 0 => novo.antes.push((d, usada)),
                d => novo.depois.push((d, usada)),
            }
        }
        novo.antes.sort_by_key(|x| -x.0);
        novo.depois.sort_by_key(|x| x.0);
        return Some(novo);
    }
    let (antes, depois) = (r.ue()?, r.ue()?);
    if antes > 16 || depois > 16 {
        return None;
    }
    let mut novo = Conjunto::default();
    for (quantos, sinal, lista) in [(antes, -1, &mut novo.antes), (depois, 1, &mut novo.depois)] {
        let mut d = 0i32;
        for _ in 0..quantos {
            let passo = r.ue()?;
            if passo >= 1 << 15 {
                return None;
            }
            d += sinal * (passo as i32 + 1);
            lista.push((d, r.bit()? == 1));
        }
    }
    Some(novo)
}
// #endregion

#[cfg(test)]
mod testes {
    use super::*;

    // Junta campos (valor, bits) num buffer
    fn bits(campos: &[(u32, u32)]) -> Vec<u8> {
        let mut b: Vec<u8> = campos
            .iter()
            .flat_map(|&(v, n)| (0..n).rev().map(move |i| ((v >> i) & 1) as u8))
            .collect();
        b.resize(b.len().div_ceil(8) * 8, 0);
        b.chunks(8)
            .map(|c| c.iter().fold(0, |a, b| (a << 1) | b))
            .collect()
    }

    // Um conjunto escrito direto e outro previsto a partir dele
    #[test]
    fn conjunto_direto_e_previsto() {
        // 2 antes (-1 usada, -3 não usada), 0 depois
        let d = bits(&[(0b011, 3), (1, 1), (1, 1), (1, 1), (0b010, 3), (0, 1)]);
        let base = ler_conjunto(&mut Bits::new(&d), &[], false).unwrap();
        assert_eq!(base.antes, vec![(-1, true), (-3, false)]);
        assert_eq!(base.distancia(), Some(1));
        // Previsto com soma -1: -2 usada, -4 fora, -1 (a própria base) usada
        let d = bits(&[(1, 1), (1, 1), (1, 1), (1, 1), (0b00, 2), (1, 1)]);
        let c = ler_conjunto(&mut Bits::new(&d), &[base], false).unwrap();
        assert_eq!(c.antes, vec![(-1, true), (-2, true)]);
    }

    // Tirar e pôr o escape volta ao mesmo; dados cortados não entram em pânico
    #[test]
    fn escape_e_dados_cortados() {
        let cru = [0, 0, 1, 0, 0, 0, 3, 9];
        let mut e = Vec::new();
        com_escape(&cru, &mut e);
        assert_eq!(e, [0, 0, 3, 1, 0, 0, 3, 0, 3, 9]);
        assert_eq!(sem_escape(&e), cru);
        for n in 0..40 {
            let _ = ler_sps(&vec![0xA5; n]);
            let _ = ler_sps(&vec![0; n]);
            let _ = ler_pps(&vec![0xFF; n]);
        }
    }
}
