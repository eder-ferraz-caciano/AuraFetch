#[allow(unused_imports)]
use super::*;

// #region Auxiliares
// O valor de um header (sem diferenciar maiúsculas)
pub(super) fn cabecalho(headers: &[Par], nome: &str) -> Option<String> {
    headers
        .iter()
        .find(|h| h.key.eq_ignore_ascii_case(nome))
        .map(|h| h.value.clone())
}

// Desfaz o %XX e o + da query
pub(super) fn decodificar(texto: &str) -> String {
    let bytes = texto.replace('+', " ").into_bytes();
    let mut saida = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(b) = u8::from_str_radix(
                std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("zz"),
                16,
            ) {
                saida.push(b);
                i += 3;
                continue;
            }
        }
        saida.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&saida).into_owned()
}
// #endregion
