//! Datas sem biblioteca: dias desde 1970 para o calendário civil (usado no ONVIF e no JWT).

// #region Calendário
// Dias desde 1970 para ano, mês e dia (algoritmo de Howard Hinnant)
pub fn data_civil(dias: i64) -> (i64, u32, u32) {
    let z = dias + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let dia = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let mes = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let ano = yoe + era * 400 + i64::from(mes <= 2);
    (ano, mes, dia)
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn datas_conhecidas() {
        assert_eq!(data_civil(0), (1970, 1, 1));
        assert_eq!(data_civil(20_804), (2026, 12, 17));
        assert_eq!(data_civil(-1), (1969, 12, 31));
    }
}
// #endregion
