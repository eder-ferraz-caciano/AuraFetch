//! Árvore, Coleção: os auxiliares da tela do HTTP.

#[allow(unused_imports)]
use super::*;

impl FrmHttp {
    // Guarda no nó se o ramo ficou aberto
    pub(super) fn lembrar_ramo(&mut self, ui: &mut Ui, aberto: bool) {
        let caminho = ui
            .get::<TreeView>(self.trvColecao.id())
            .and_then(|t| t.last_toggled());
        let Some(id) = caminho.and_then(|c| exibicao::id_de(&self.data.caminhos, &c)) else {
            return;
        };
        if let Some(no) = modelo::achar_mut(&mut self.data.banco.collection, &id) {
            no.expanded = Some(aberto);
            self.agendar_gravacao(ui);
        }
    }

    // Refaz a árvore a partir da coleção e mantém o nó aberto escolhido
    pub(super) fn redesenhar_arvore(&mut self, ui: &mut Ui) {
        let (nos, caminhos) = exibicao::arvore(&self.data.banco.collection);
        let escolhido = self
            .data
            .atual
            .as_deref()
            .and_then(|id| exibicao::caminho_de(&caminhos, id));
        self.data.caminhos = caminhos;
        if let Some(arvore) = ui.get_mut::<TreeView>(self.trvColecao.id()) {
            arvore.set_nodes(nos);
            arvore.set_selected_path(escolhido);
        }
        ui.invalidate();
        let tem = self.data.atual.is_some();
        self.btnDuplicar.set_enabled(ui, tem);
        self.btnExcluir.set_enabled(ui, tem);
    }

    // Põe um nó novo na pasta ou workspace do nó aberto (sem workspace, cria um)
    pub(super) fn incluir(&mut self, ui: &mut Ui, no: No) {
        if self.data.banco.collection.is_empty() {
            self.data
                .banco
                .collection
                .push(modelo::novo_workspace("Meu workspace"));
        }
        let aberto = self
            .data
            .atual
            .as_deref()
            .and_then(|id| modelo::achar(&self.data.banco.collection, id))
            .cloned();
        let destino = match aberto {
            Some(n) if n.tipo != "request" => n.id,
            Some(n) => self
                .pai_de(&n.id)
                .unwrap_or_else(|| self.data.banco.collection[0].id.clone()),
            None => self.data.banco.collection[0].id.clone(),
        };
        let novo = no.id.clone();
        let _ = modelo::inserir(&mut self.data.banco.collection, &destino, no);
        self.depois_de_mudar(ui, Some(novo));
    }

    // O id do pai de um nó
    pub(super) fn pai_de(&self, id: &str) -> Option<String> {
        let trilha = modelo::caminho(&self.data.banco.collection, id);
        trilha.len().checked_sub(2).map(|i| trilha[i].id.clone())
    }

    // Depois de criar, duplicar ou excluir: grava, redesenha e abre o nó
    pub(super) fn depois_de_mudar(&mut self, ui: &mut Ui, abrir: Option<String>) {
        self.gravar_agora(ui);
        self.data.atual = abrir.clone();
        self.redesenhar_arvore(ui);
        self.abrir(ui, abrir);
    }
}
