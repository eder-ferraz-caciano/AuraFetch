//! Gravação: os auxiliares da tela do HTTP.

#[allow(unused_imports)]
use super::*;

impl FrmHttp {
    // Grava daqui a pouco (várias teclas viram uma gravação)
    pub(super) fn agendar_gravacao(&mut self, ui: &mut Ui) {
        self.tmrGravar.set_enabled(ui, false);
        self.tmrGravar.set_enabled(ui, true);
        self.atualizar_codigo(ui);
    }

    // Grava a coleção agora (sem arquivo válido, não grava por cima)
    pub(super) fn gravar_agora(&mut self, ui: &mut Ui) {
        self.tmrGravar.set_enabled(ui, false);
        if self.data.arquivo.as_os_str().is_empty() {
            return;
        }
        // No arquivo, só a marca: as senhas e tokens vão para o chaveiro do sistema
        let (copia, aviso) = crate::modulos::http::segredos::para_gravar(&self.data.banco);
        if let Some(aviso) = aviso
            && !self.data.aviso_cofre
        {
            self.data.aviso_cofre = true;
            self.aviso(ui, &format!("⚠ {aviso}"));
            self.log(ui, &format!("⚠ {aviso}"));
        }
        // Grava noutra thread: o erro volta à tela pelo poster
        let poster = ui.poster();
        let dono = self.form.id();
        armazenamento::gravar_em_segundo_plano(self.data.arquivo.clone(), copia, move |r| {
            if let Err(erro) = r {
                poster.post(move |ui| {
                    ui.with_form::<FrmHttp>(dono, move |form, ui| {
                        form.aviso(ui, &format!("✖ {erro}"));
                        form.log(ui, &format!("✖ {erro}"));
                    });
                });
            }
        });
    }

    // Ao fechar o app: grava o que ainda esperava a pausa do timer
    pub fn gravar_pendente(&mut self, ui: &mut Ui) {
        if self.tmrGravar.enabled(ui) {
            self.gravar_agora(ui);
        }
    }
}
