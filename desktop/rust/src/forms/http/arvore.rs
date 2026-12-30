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
        let busca = self.edtBusca.text(ui);
        let (nos, caminhos) = exibicao::arvore_filtrada(&self.data.banco.collection, &busca);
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
        // Com busca ativa, o novo (ainda "Nova requisição") sumiria do filtro: limpa a busca
        if !self.edtBusca.text(ui).trim().is_empty() {
            self.edtBusca.set_text(ui, "");
        }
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

    // #region Arrastar
    // O nó no ponto (coordenadas da árvore) e a altura relativa dentro da linha (0 a 1)
    pub(super) fn no_no_ponto(&self, ui: &Ui, x: f32, y: f32) -> Option<(String, f32)> {
        let arvore = ui.get::<TreeView>(self.trvColecao.id())?;
        self.data.caminhos.iter().find_map(|(caminho, no)| {
            let linha = arvore.node_rects(caminho)?.row;
            let dentro = x >= linha.x
                && x <= linha.x + linha.width
                && y >= linha.y
                && y < linha.y + linha.height;
            dentro.then(|| (no.clone(), ((y - linha.y) / linha.height.max(1.0)).clamp(0.0, 1.0)))
        })
    }

    // O mouse em coordenadas da árvore (o do evento muda de referência no meio do arrasto)
    pub(super) fn mouse_na_arvore(&self, ui: &Ui) -> Option<(f32, f32)> {
        let id = self.trvColecao.id();
        let ponto = ui.pointer_position(ui.root_of(id))?;
        let area = ui.absolute_rect(id)?;
        Some((ponto.x - area.x, ponto.y - area.y))
    }

    // Apertou numa linha: pode virar arrasto (workspace não se move)
    pub(super) fn comecar_arrasto(&mut self, ui: &Ui, x: f32, y: f32) {
        self.data.arrastando = self
            .no_no_ponto(ui, x, y)
            .filter(|(id, _)| {
                modelo::achar(&self.data.banco.collection, id).is_some_and(|n| n.tipo != "workspace")
            })
            .map(|(id, _)| (id, (x, y), false));
    }

    // Andou com o botão apertado: passou de 6 pontos, vira arrasto e diz o que acontece
    pub(super) fn mover_arrasto(&mut self, ui: &mut Ui, x: f32, y: f32) {
        let Some((id, inicio, ativo)) = self.data.arrastando.clone() else {
            return;
        };
        if !ativo && (x - inicio.0).abs().max((y - inicio.1).abs()) < 6.0 {
            return;
        }
        if let Some(a) = self.data.arrastando.as_mut() {
            a.2 = true;
        }
        // Sem texto ao vivo (um aviso acima da árvore a empurraria): a linha de destino fica marcada
        let alvo = self.no_no_ponto(ui, x, y).and_then(|(alvo, _)| exibicao::caminho_de(&self.data.caminhos, &alvo));
        if let Some(arvore) = ui.get_mut::<TreeView>(self.trvColecao.id()) {
            arvore.set_selected_path(alvo);
        }
        ui.invalidate();
        let _ = id;
    }

    // Soltou: se arrastava, move o nó para o ponto
    pub(super) fn terminar_arrasto(&mut self, ui: &mut Ui, x: f32, y: f32) {
        let Some((id, _, true)) = self.data.arrastando.take() else {
            self.data.arrastando = None;
            return;
        };
        if let Some((alvo, fracao)) = self.no_no_ponto(ui, x, y) {
            self.soltar_no(ui, &id, &alvo, fracao);
        } else {
            self.redesenhar_arvore(ui);
        }
    }

    // Em cima/embaixo da linha reordena; no meio de pasta (ou em workspace) entra nela
    fn posicao_de(&self, alvo: &str, fracao: f32) -> (modelo::Posicao, String) {
        let no = modelo::achar(&self.data.banco.collection, alvo);
        let posicao = match no.map(|n| n.tipo.as_str()) {
            Some("workspace") => modelo::Posicao::Dentro,
            Some("request") if fracao < 0.5 => modelo::Posicao::Antes,
            Some("request") => modelo::Posicao::Depois,
            _ if fracao < 0.25 => modelo::Posicao::Antes,
            _ if fracao > 0.75 => modelo::Posicao::Depois,
            _ => modelo::Posicao::Dentro,
        };
        (posicao, no.map(|n| n.name.clone()).unwrap_or_default())
    }

    // Move o nó arrastado; a recusa vira aviso e nada muda
    fn soltar_no(&mut self, ui: &mut Ui, arrastado: &str, alvo: &str, fracao: f32) {
        let (posicao, _) = self.posicao_de(alvo, fracao);
        // Scripts que estavam desligados não passam a rodar só por mudar de workspace
        let banco = &self.data.banco;
        let ws = |id: &str| modelo::caminho(&banco.collection, id).first().map(|n| n.id.clone());
        if ws(arrastado) != ws(alvo)
            && modelo::achar(&banco.collection, arrastado).is_some_and(tem_script)
            && !crate::modulos::http::script_fila::ligados(banco, arrastado)
            && crate::modulos::http::script_fila::ligados(banco, alvo)
        {
            self.redesenhar_arvore(ui);
            self.aviso_colecao(
                ui,
                "⚠ Este item tem scripts e vem de um workspace com scripts desligados: leia os scripts e ligue-os no workspace de origem antes de mover para um com scripts ligados.",
            );
            return;
        }
        match modelo::mover(&mut self.data.banco.collection, arrastado, alvo, posicao) {
            Ok(()) => {
                self.redesenhar_arvore(ui);
                // Ligado/desligado agora é o do workspace novo
                self.mostrar_chave_scripts(ui);
                self.agendar_gravacao(ui);
            }
            Err(erro) => {
                self.redesenhar_arvore(ui);
                self.aviso_colecao(ui, &format!("⚠ {erro}"));
            }
        }
    }
    // #endregion

    // #region Menu do item e renomear
    // Liga só o que vale para o item aberto (cURL só em requisição; sair da pasta só dentro de pasta)
    pub(super) fn preparar_menu_item(&mut self, ui: &mut Ui) {
        let nos = &self.data.banco.collection;
        let atual = self.data.atual.as_deref().and_then(|id| modelo::achar(nos, id));
        let tipo = atual.map(|n| n.tipo.clone()).unwrap_or_default();
        let dentro_de_pasta = atual
            .and_then(|n| modelo::pai(nos, &n.id))
            .is_some_and(|p| p.tipo == "folder");
        let tem = atual.is_some();
        for item in [self.mniRenomear, self.mniDuplicar, self.mniMoverCima, self.mniMoverBaixo, self.mniExcluir] {
            item.set_enabled(ui, tem);
        }
        self.mniCopiarCurl.set_enabled(ui, tipo == "request");
        self.mniMoverFora.set_enabled(ui, dentro_de_pasta);
    }

    // Abre o campo de renomear com o nome do item aberto
    pub(super) fn comecar_renomear(&mut self, ui: &mut Ui) {
        let Some(nome) = self
            .data
            .atual
            .as_deref()
            .and_then(|id| modelo::achar(&self.data.banco.collection, id))
            .map(|n| n.name.clone())
        else {
            return;
        };
        self.data.renomeando = true;
        self.pnlRenomear.set_visible(ui, true);
        self.edtRenomear.set_auto_select(ui, true);
        self.edtRenomear.set_text(ui, nome);
        ui.set_focus(self.edtRenomear.id());
    }

    // Fecha o campo de renomear; com `gravar`, troca o nome (vazio não troca, como antes)
    pub(super) fn terminar_renomear(&mut self, ui: &mut Ui, gravar: bool) {
        if !std::mem::take(&mut self.data.renomeando) {
            return;
        }
        self.pnlRenomear.set_visible(ui, false);
        let nome = self.edtRenomear.text(ui).trim().to_string();
        if !gravar || nome.is_empty() {
            return;
        }
        let Some(id) = self.data.atual.clone() else {
            return;
        };
        if let Some(no) = modelo::achar_mut(&mut self.data.banco.collection, &id) {
            no.name = nome.clone();
            if let Some(r) = no.request.as_mut() {
                r.name = nome.clone();
            }
        }
        self.edtNome.set_text(ui, nome);
        self.depois_de_mudar(ui, Some(id));
    }

    // Sobe, desce ou tira da pasta o item aberto
    pub(super) fn mover_item(&mut self, ui: &mut Ui, passo: i32) {
        let Some(id) = self.data.atual.clone() else {
            return;
        };
        let nos = &mut self.data.banco.collection;
        let resultado = if passo == 0 {
            match modelo::pai(nos, &id).map(|p| (p.id.clone(), p.tipo.clone())) {
                Some((pasta, tipo)) if tipo == "folder" => {
                    modelo::mover(nos, &id, &pasta, modelo::Posicao::Depois)
                }
                _ => Err("O item já está fora de pasta.".into()),
            }
        } else {
            modelo::mover_irmao(nos, &id, passo)
        };
        match resultado {
            Ok(()) => {
                self.aviso_colecao(ui, "");
                self.depois_de_mudar(ui, Some(id));
            }
            Err(e) => self.aviso_colecao(ui, &format!("⚠ {e}")),
        }
    }

    // Copia o item aberto como cURL (com variáveis e auth herdada resolvidas)
    pub(super) fn copiar_como_curl(&mut self, ui: &mut Ui) {
        let (Some(id), Some(r)) = (self.data.atual.clone(), self.requisicao_atual().cloned()) else {
            return;
        };
        let texto = match montagem::montar(&self.data.banco, &id, &r) {
            Ok(p) => {
                let fonte = intercambio::fonte(&r, &montagem::escopo(&self.data.banco, &id));
                intercambio::codigo(0, &p, &fonte).0
            }
            Err(e) => return crate::compartilhado::avisos::erro(ui, "Não gerou o cURL", &e),
        };
        match self.clpArea.copy_text(ui, &texto) {
            Ok(_) => crate::compartilhado::avisos::copiado(ui, &texto),
            Err(e) => crate::compartilhado::avisos::erro(ui, "Não copiou", &e.to_string()),
        }
    }
    // #endregion
}

// O nó (ou algo dentro dele) tem script de antes ou de depois?
fn tem_script(no: &No) -> bool {
    let cheio = |t: &Option<String>| t.as_deref().is_some_and(|t| !t.trim().is_empty());
    no.request.as_ref().is_some_and(|r| cheio(&r.pre_request_script) || cheio(&r.post_response_script))
        || no.folder_config.as_ref().is_some_and(|c| cheio(&c.pre_request_script) || cheio(&c.post_response_script))
        || no.children.as_deref().unwrap_or(&[]).iter().any(tem_script)
}
