//! TLS do app: o rustls vem com dois provedores de criptografia (ring, pelo ureq, e aws-lc,
//! pelo Aylis) e, com os dois, não escolhe sozinho: o primeiro wss:// dava panic. O app
//! instala o aws-lc (com pós-quântico) como padrão do processo antes de qualquer conexão.

use std::sync::Once;

// #region Provedor
static INSTALAR: Once = Once::new();

// Instala o aws-lc como provedor padrão do rustls (uma vez; se já houver um, mantém)
pub fn instalar_provedor() {
    INSTALAR.call_once(|| {
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    });
}
// #endregion

// #region Mensagens
// Erro de certificado em português (autoassinado, vencido, de outro nome), se for o caso
pub fn erro_certificado(texto: &str) -> Option<String> {
    let t = texto.to_ascii_lowercase();
    let motivo = if t.contains("unknownissuer")
        || t.contains("unknown issuer")
        || t.contains("selfsigned")
        || t.contains("self-signed")
        || t.contains("self signed")
        || t.contains("causedasendentity")
    {
        "autoassinado ou emitido por uma autoridade desconhecida"
    } else if t.contains("expired") || t.contains("notvalidyet") {
        "fora da validade"
    } else if t.contains("notvalidforname") || t.contains("not valid for name") {
        "emitido para outro nome de servidor"
    } else if t.contains("certificate") || t.contains("badcertificate") {
        "inválido"
    } else {
        return None;
    };
    Some(format!(
        "O certificado do servidor não é confiável ({motivo}). O AuraFetch não aceita certificado sem verificação."
    ))
}
// #endregion

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn mensagens_de_certificado() {
        let e = erro_certificado("invalid peer certificate: UnknownIssuer").unwrap();
        assert!(e.contains("autoassinado"));
        assert!(erro_certificado("connection refused").is_none());
        instalar_provedor();
        instalar_provedor();
        assert!(rustls::crypto::CryptoProvider::get_default().is_some());
    }
}
