//! A senha das câmeras salvas no chaveiro do sistema (Secret Service / libsecret, o mesmo
//! do GNOME Chaves e do KWallet): nunca em arquivo. A chave é o endereço sem a senha.

use keyring::Entry;

// #region Chaveiro
/// O nome do serviço no chaveiro (aparece no gerenciador de senhas do sistema).
const SERVICO: &str = "AuraFetch RTSP";

// Guarda a senha da câmera (o endereço sem a senha é a chave)
pub fn guardar(chave: &str, senha: &str) -> Result<(), String> {
    entrada(chave)?.set_password(senha).map_err(traduzir)
}

// A senha guardada da câmera, se houver
pub fn ler(chave: &str) -> Result<Option<String>, String> {
    match entrada(chave)?.get_password() {
        Ok(senha) => Ok(Some(senha)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(erro) => Err(traduzir(erro)),
    }
}

// Apaga a senha guardada (sem erro quando não havia)
pub fn esquecer(chave: &str) -> Result<(), String> {
    match entrada(chave)?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(erro) => Err(traduzir(erro)),
    }
}
// #endregion

// #region Auxiliares
// A entrada do chaveiro para a câmera
fn entrada(chave: &str) -> Result<Entry, String> {
    Entry::new(SERVICO, &crate::compartilhado::texto::chave_do_chaveiro(chave)).map_err(traduzir)
}

// Os erros do chaveiro em português
fn traduzir(erro: keyring::Error) -> String {
    match erro {
        keyring::Error::PlatformFailure(_) | keyring::Error::NoStorageAccess(_) => {
            if cfg!(windows) {
                "o Gerenciador de Credenciais do Windows não está disponível.".into()
            } else {
                "o chaveiro do sistema não está disponível (instale/abra o GNOME Chaves ou o KWallet)."
                    .into()
            }
        }
        keyring::Error::NoEntry => "não há senha guardada para esta câmera.".into(),
        outro => format!("o chaveiro recusou: {outro}"),
    }
}
// #endregion
