//! Confirmação: os auxiliares da tela do HTTP.

#[allow(unused_imports)]
use super::*;

impl FrmHttp {
    // Mostra a barra de confirmação no topo do editor (sem diálogo do sistema)
    pub(super) fn confirmar(&mut self, ui: &mut Ui, acao: Acao, pergunta: &str, botao: &str) {
        self.data.confirmar = Some(acao);
        self.lblConfirma.set_text(ui, pergunta);
        self.btnConfirmaSim.set_text(ui, botao);
        self.pnlConfirma.set_visible(ui, true);
        ui.set_focus(self.btnConfirmaNao.id());
    }

    // Esconde a barra e esquece o pedido
    pub(super) fn fechar_confirmacao(&mut self, ui: &mut Ui) {
        self.data.confirmar = None;
        self.pnlConfirma.set_visible(ui, false);
    }

    // Pede para excluir o nó aberto
    pub(super) fn pedir_exclusao(&mut self, ui: &mut Ui) {
        let Some(id) = self.data.atual.clone() else {
            return;
        };
        let Some(no) = modelo::achar(&self.data.banco.collection, &id) else {
            return;
        };
        let quantas = crate::compartilhado::texto::plural(
            contar_requisicoes(no),
            "requisição",
            "requisições",
        );
        let o_que = match no.tipo.as_str() {
            "request" => format!("a requisição \"{}\"", no.name),
            "folder" => format!("a pasta \"{}\" ({quantas})", no.name),
            _ => format!(
                "o workspace \"{}\" ({quantas}, ambientes e histórico)",
                no.name
            ),
        };
        let pergunta = format!("Excluir {o_que}? Não dá para desfazer.");
        self.confirmar(ui, Acao::ExcluirNo(id), &pergunta, "Excluir");
    }
}
