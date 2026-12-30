//! Auxiliares: os auxiliares da tela do HTTP.

#[allow(unused_imports)]
use super::*;

impl FrmHttp {
    // O nó aberto, para alterar
    pub(super) fn no_atual_mut(&mut self) -> Option<&mut No> {
        let id = self.data.atual.clone()?;
        modelo::achar_mut(&mut self.data.banco.collection, &id)
    }

    // A requisição aberta
    pub(super) fn requisicao_atual(&self) -> Option<&Requisicao> {
        let id = self.data.atual.as_deref()?;
        modelo::achar(&self.data.banco.collection, id)?
            .request
            .as_ref()
    }

    // A configuração da pasta aberta
    pub(super) fn pasta_atual(&self) -> Option<&ConfigPasta> {
        let id = self.data.atual.as_deref()?;
        modelo::achar(&self.data.banco.collection, id)?
            .folder_config
            .as_ref()
    }

    // O workspace do nó aberto
    pub(super) fn workspace_atual(&self) -> Option<&No> {
        let id = self.data.atual.as_deref()?;
        modelo::caminho(&self.data.banco.collection, id)
            .first()
            .copied()
    }

    // O workspace do nó aberto, para alterar
    pub(super) fn workspace_atual_mut(&mut self) -> Option<&mut No> {
        let id = self.workspace_atual()?.id.clone();
        modelo::achar_mut(&mut self.data.banco.collection, &id)
    }

    // Altera a requisição aberta; diz se algo mudou
    pub(super) fn alterar(&mut self, mudar: impl FnOnce(&mut Requisicao) -> bool) -> bool {
        self.no_atual_mut()
            .and_then(|n| n.request.as_mut())
            .is_some_and(mudar)
    }

    // Altera a configuração da pasta aberta; diz se algo mudou
    pub(super) fn alterar_pasta(&mut self, mudar: impl FnOnce(&mut ConfigPasta) -> bool) -> bool {
        self.no_atual_mut()
            .filter(|n| n.tipo == "folder")
            .map(|n| n.folder_config.get_or_insert_with(ConfigPasta::default))
            .is_some_and(mudar)
    }

    // A linha de aviso em cima do editor (vazia some)
    pub(super) fn aviso(&self, ui: &mut Ui, texto: &str) {
        self.lblAviso.set_text(ui, texto);
        self.lblAviso.set_visible(ui, !texto.is_empty());
    }

    // Mostra o painel do tipo do nó (requisição, pasta, workspace) ou o estado vazio
    pub(super) fn painel(&self, ui: &mut Ui, tipo: &str) {
        self.estVazio.set_visible(ui, tipo.is_empty());
        self.pnlNome.set_visible(ui, !tipo.is_empty());
        self.pnlRequisicao.set_visible(ui, tipo == "request");
        self.cmbAmbienteReq.set_visible(ui, tipo == "request");
        if tipo != "request" {
            self.pnlWs.set_visible(ui, false);
        }
        self.pnlPasta.set_visible(ui, tipo == "folder");
        self.pnlWorkspace.set_visible(ui, tipo == "workspace");
        let dica = match tipo {
            "folder" => "Nome da pasta",
            "workspace" => "Nome do workspace",
            _ => "Nome da requisição",
        };
        let _ = ui.set_prop(self.edtNome.id(), "placeholder", dica);
    }

    // Os controles da auth da requisição
    pub(super) fn controles_requisicao(&self) -> ControlesAuth {
        ControlesAuth {
            tipo: self.cmbAuth,
            onde: self.cmbApiKeyOnde,
            painel1: self.pnlAuth1,
            painel2: self.pnlAuth2,
            rotulo1: self.lblAuth1,
            rotulo2: self.lblAuth2,
            campo1: self.edtAuth1,
            campo2: self.edtAuth2,
            dica: self.lblAuthHerdada,
        }
    }

    // Os controles da auth da pasta
    pub(super) fn controles_pasta(&self) -> ControlesAuth {
        ControlesAuth {
            tipo: self.cmbAuthPasta,
            onde: self.cmbApiKeyOndePasta,
            painel1: self.pnlAuthPasta1,
            painel2: self.pnlAuthPasta2,
            rotulo1: self.lblAuthPasta1,
            rotulo2: self.lblAuthPasta2,
            campo1: self.edtAuthPasta1,
            campo2: self.edtAuthPasta2,
            dica: self.lblAuthPastaDica,
        }
    }
}
