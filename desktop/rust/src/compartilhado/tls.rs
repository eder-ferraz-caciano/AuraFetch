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

// A configuração TLS dos clientes (HTTPS e wss): as raízes públicas (webpki-roots) mais os
// certificados do sistema (uma CA instalada no Fedora, ou SSL_CERT_FILE/SSL_CERT_DIR)
pub fn config_cliente() -> std::sync::Arc<rustls::ClientConfig> {
    static CONFIG: std::sync::OnceLock<std::sync::Arc<rustls::ClientConfig>> =
        std::sync::OnceLock::new();
    CONFIG
        .get_or_init(|| {
            let mut raizes = rustls::RootCertStore {
                roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
            };
            // Um certificado ruim no sistema não derruba os outros
            let (_aceitos, _ignorados) =
                raizes.add_parsable_certificates(rustls_native_certs::load_native_certs().certs);
            std::sync::Arc::new(
                rustls::ClientConfig::builder_with_provider(std::sync::Arc::new(
                    rustls::crypto::aws_lc_rs::default_provider(),
                ))
                .with_safe_default_protocol_versions()
                .expect("protocolos padrão do aws-lc")
                .with_root_certificates(raizes)
                .with_no_client_auth(),
            )
        })
        .clone()
}

// TLS do ureq 3: as raízes do sistema (que já trazem as da Mozilla); sem nenhuma, as embutidas
pub fn config_ureq() -> ureq3::tls::TlsConfig {
    static CONFIG: std::sync::OnceLock<ureq3::tls::TlsConfig> = std::sync::OnceLock::new();
    CONFIG
        .get_or_init(|| {
            let nativos = rustls_native_certs::load_native_certs().certs;
            let raizes = if nativos.is_empty() {
                ureq3::tls::RootCerts::WebPki
            } else {
                let certificados: Vec<_> = nativos
                    .iter()
                    .map(|c| ureq3::tls::Certificate::from_der(c.as_ref()).to_owned())
                    .collect();
                ureq3::tls::RootCerts::new_with_certs(&certificados)
            };
            ureq3::tls::TlsConfig::builder().root_certs(raizes).build()
        })
        .clone()
}

// Como `config_ureq`, mas sem conferir o certificado (opção "TLS inseguro" da requisição)
pub fn config_ureq_inseguro() -> ureq3::tls::TlsConfig {
    ureq3::tls::TlsConfig::builder()
        .root_certs(ureq3::tls::RootCerts::WebPki)
        .disable_verification(true)
        .build()
}

// Falha de TLS em português: certificado, porta sem TLS, recusa do servidor (nada em inglês)
pub fn erro_tls(texto: &str) -> String {
    if let Some(certificado) = erro_certificado(texto) {
        return certificado;
    }
    let t = texto.to_ascii_lowercase();
    if t.contains("corrupt message")
        || t.contains("invalidcontenttype")
        || t.contains("invalidmessage")
        || t.contains("wrong version")
    {
        "O servidor não respondeu TLS nessa porta (é ws:// ou http://?).".into()
    } else if t.contains("handshakefailure")
        || t.contains("handshake failure")
        || t.contains("protocolversion")
        || t.contains("peerincompatible")
    {
        "O servidor recusou o TLS (versão ou cifra incompatível).".into()
    } else if t.contains("unexpected eof")
        || t.contains("unexpectedeof")
        || t.contains("close_notify")
    {
        "O servidor fechou a conexão no meio do TLS.".into()
    } else {
        "Falha no TLS ao falar com o servidor.".into()
    }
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
        let e = erro_tls("received corrupt message of type InvalidContentType");
        assert_eq!(
            e,
            "O servidor não respondeu TLS nessa porta (é ws:// ou http://?)."
        );
        assert!(!erro_tls("AlertReceived(HandshakeFailure)").contains("Handshake"));
        assert!(config_cliente().alpn_protocols.is_empty());
        instalar_provedor();
        instalar_provedor();
        assert!(rustls::crypto::CryptoProvider::get_default().is_some());
    }
}
