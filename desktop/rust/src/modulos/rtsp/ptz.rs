//! O que a câmera oferece de PTZ na rede local. Só o ONVIF tem comando local documentado;
//! câmeras Yoosee/Gwell fazem PTZ, áudio e sirene pelo P2P cifrado do app delas (porta 5000),
//! que não dá para falar de fora: para elas o painel diz isso, em vez de setas mortas.

use super::onvif;

// #region Tipos
/// O PTZ que a câmera deixou ver.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Capacidade {
    /// Ainda não procurado.
    #[default]
    Desconhecida,
    /// O ONVIF respondeu nesta porta: as setas funcionam.
    Onvif(u16),
    /// Nenhuma porta ONVIF respondeu: sem PTZ local.
    SemOnvif,
}
// #endregion

// #region Leitura
// Procura o ONVIF nas portas comuns (o mesmo que o Procurar faz), com o log de cada porta
pub fn verificar(host: &str) -> (Capacidade, Vec<String>) {
    let (porta, log) = onvif::descobrir_porta(host, None);
    (porta.map_or(Capacidade::SemOnvif, Capacidade::Onvif), log)
}

// A frase do painel de PTZ para cada caso
pub fn frase(capacidade: &Capacidade) -> String {
    match capacidade {
        Capacidade::Desconhecida => {
            "Ver ao vivo (ou Procurar) confere se esta câmera tem PTZ por ONVIF.".into()
        }
        Capacidade::Onvif(porta) => {
            format!("✔ ONVIF na porta {porta}: segure uma seta para mover a câmera.")
        }
        Capacidade::SemOnvif => format!(
            "Sem PTZ na rede local: nenhuma porta ONVIF respondeu ({}). \
             Câmeras Yoosee só movem, falam e tocam sirene pelo app delas.",
            portas()
        ),
    }
}

// As portas procuradas, "80, 8080, …"
fn portas() -> String {
    onvif::PORTAS_COMUNS
        .iter()
        .map(u16::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    // Sem ONVIF a frase diz por quê e não promete setas; com ONVIF diz a porta
    #[test]
    fn frases_do_ptz() {
        let sem = frase(&Capacidade::SemOnvif);
        assert!(
            sem.contains("Sem PTZ na rede local") && sem.contains("8899"),
            "{sem}"
        );
        assert!(frase(&Capacidade::Onvif(8899)).contains("porta 8899"));
    }

    // Uma câmera sem nenhuma porta ONVIF aberta dá SemOnvif
    #[test]
    fn host_sem_onvif() {
        let (c, log) = verificar("127.0.0.1");
        // Nesta máquina nenhuma das portas comuns fala ONVIF
        assert_eq!(c, Capacidade::SemOnvif, "{log:?}");
        assert_eq!(log.len(), onvif::PORTAS_COMUNS.len());
    }
}
// #endregion
