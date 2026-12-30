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
        // Envio em produção recusado: o status diz isso (e não o do envio anterior)
        if matches!(self.data.confirmar, Some(Acao::EnviarEmProducao(_)) | Some(Acao::ScriptsEmProducao(..))) {
            self.lblStatus.set_text(ui, "Cancelado: nada foi enviado.");
        }
        if let Some(Acao::PropostaMcp(id, _)) = &self.data.confirmar {
            let id = id.clone();
            self.recusar_proposta(&id);
        }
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

    // #region Corpos dos eventos
    // Confirmou: faz o que estava pedido
    pub(super) fn executar_confirmado(&mut self, ui: &mut Ui) {
        let Some(acao) = self.data.confirmar.take() else {
            return self.fechar_confirmacao(ui);
        };
        self.fechar_confirmacao(ui);
        match acao {
            Acao::ExcluirNo(id) => {
                let nome = modelo::achar(&self.data.banco.collection, &id)
                    .map(|n| n.name.clone())
                    .unwrap_or_default();
                let pai = self.pai_de(&id);
                modelo::remover(&mut self.data.banco.collection, &id);
                self.log(ui, &format!("Excluído: {nome}"));
                crate::compartilhado::avisos::sucesso(ui, "Excluído", &nome);
                self.depois_de_mudar(ui, pai);
            }
            Acao::ExcluirAmbiente(id) => {
                if let Some(config) = self
                    .workspace_atual_mut()
                    .and_then(|w| w.workspace_config.as_mut())
                {
                    config.environments.retain(|a| a.id != id);
                    if config.active_environment_id.as_deref() == Some(id.as_str()) {
                        config.active_environment_id =
                            config.environments.first().map(|a| a.id.clone());
                    }
                }
                self.gravar_agora(ui);
                let primeiro = self.ambientes().first().map(|a| a.id.clone());
                self.mostrar_ambiente_editado(ui, primeiro);
                self.mostrar_ambientes_do_workspace(ui);
            }
            Acao::SobrescreverExportacao(destino) => self.gravar_exportacao(ui, &destino),
            Acao::ExportarComSegredos(destino) => self.exportar_em(ui, &destino, true),
            Acao::SobrescreverRelatorio(destino) => self.gravar_relatorio(ui, &destino),
            Acao::EnviarEmProducao(id) => {
                if self.data.atual.as_deref() == Some(id.as_str()) {
                    self.data.producao_confirmada = Some(id);
                    self.enviar_requisicao(ui);
                }
            }
            Acao::ScriptPergunta(tx) => {
                let _ = tx.send(true);
            }
            Acao::PropostaMcp(id, requisicao) => self.aceitar_proposta(ui, id, requisicao),
            Acao::ScriptsEmProducao(id, antes) => self.repetir_scripts_em_producao(ui, id, antes),
            Acao::RodarRunnerEmProducao(dono) => {
                if self.data.atual.as_deref() == Some(dono.as_str()) {
                    self.data.producao_confirmada = Some(dono);
                    self.rodar_runner(ui);
                }
            }
            Acao::LimparHistorico => {
                if let Some(config) = self
                    .workspace_atual_mut()
                    .and_then(|w| w.workspace_config.as_mut())
                {
                    config.history.clear();
                }
                self.mostrar_historico(ui);
                self.gravar_agora(ui);
            }
        }
    }
    // #endregion
}
