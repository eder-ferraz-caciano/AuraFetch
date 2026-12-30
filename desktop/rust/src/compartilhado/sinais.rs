//! Fim pedido pelo sistema (SIGTERM, SIGINT, SIGHUP): grava a coleção antes de sair.

use aylis::prelude::handles::Handle;

// #region Sinais
// Bloqueia os sinais de fim nesta thread (as que nascem depois herdam): só a vigia os recebe
pub fn bloquear() {
    // SAFETY: sigset_t local, inicializado pelo sigemptyset antes do uso
    unsafe {
        let mut conjunto: libc::sigset_t = std::mem::zeroed();
        libc::sigemptyset(&mut conjunto);
        for s in [libc::SIGTERM, libc::SIGINT, libc::SIGHUP] {
            libc::sigaddset(&mut conjunto, s);
        }
        libc::pthread_sigmask(libc::SIG_BLOCK, &conjunto, std::ptr::null_mut());
    }
}

// Uma thread espera o sinal; ao chegar, a tela grava o pendente, espera o disco e o app sai
pub fn vigiar(poster: aylis::prelude::Poster) {
    std::thread::spawn(move || {
        // SAFETY: o mesmo conjunto bloqueado acima; sigwait só escreve em `sinal`
        let sinal = unsafe {
            let mut conjunto: libc::sigset_t = std::mem::zeroed();
            libc::sigemptyset(&mut conjunto);
            for s in [libc::SIGTERM, libc::SIGINT, libc::SIGHUP] {
                libc::sigaddset(&mut conjunto, s);
            }
            let mut sinal = 0;
            libc::sigwait(&conjunto, &mut sinal);
            sinal
        };
        // Se a tela não responder (ou o disco travar), sai assim mesmo depois do prazo
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_secs(15));
            std::process::exit(128 + sinal);
        });
        let (tx, rx) = std::sync::mpsc::channel();
        poster.post(move |ui| {
            if let Some(c) = crate::generated::FrmHttp::components(ui) {
                let dono = c.form.id();
                ui.with_form::<crate::generated::FrmHttp>(dono, |http, ui| http.gravar_pendente(ui));
            }
            let _ = tx.send(());
        });
        let _ = rx.recv_timeout(std::time::Duration::from_secs(3));
        crate::modulos::http::armazenamento::esperar_gravacoes();
        std::process::exit(128 + sinal);
    });
}
// #endregion
