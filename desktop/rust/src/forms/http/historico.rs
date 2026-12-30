//! Histórico e console: os auxiliares da tela do HTTP.

#[allow(unused_imports)]
use super::*;

impl FrmHttp {
    // A lista do histórico do workspace do nó aberto
    pub(super) fn mostrar_historico(&mut self, ui: &mut Ui) {
        let historico = self
            .workspace_atual()
            .and_then(|w| w.workspace_config.as_ref())
            .map(|c| c.history.clone())
            .unwrap_or_default();
        self.data.historico_ids = historico.iter().map(|h| h.request_id.clone()).collect();
        let linhas: Vec<String> = historico.iter().map(linha_historico).collect();
        self.lstHistorico.set_items(ui, &linhas);
        self.btnLimparHistorico.set_enabled(ui, !linhas.is_empty());
    }

    // Escreve uma linha no console (com a hora)
    pub(super) fn log(&mut self, ui: &mut Ui, texto: &str) {
        let hora = chrono::Local::now().format("%H:%M:%S").to_string();
        // Uma linha enorme (URL de 120 KB num erro) custava centenas de MB no desenho
        for linha in texto.lines() {
            let linha = crate::compartilhado::texto::encurtar(linha, 2000);
            self.data.console.push_back(format!("{hora}  {linha}"));
        }
        while self.data.console.len() > CONSOLE_MAXIMO {
            self.data.console.pop_front();
        }
        let tudo: Vec<&str> = self.data.console.iter().map(String::as_str).collect();
        self.memConsole.set_text(ui, tudo.join("\n"));
    }
}
