//! Pasta, Workspace e ambientes: os auxiliares da tela do HTTP.

#[allow(unused_imports)]
use super::*;

impl FrmHttp {
    // Preenche o editor da pasta: auth, headers e variáveis que ela passa
    pub(super) fn abrir_pasta(&mut self, ui: &mut Ui, no: &No) {
        let config = no.folder_config.clone().unwrap_or_default();
        let auth = AUTH
            .iter()
            .position(|a| *a == config.auth.tipo)
            .unwrap_or(1);
        self.cmbAuthPasta.set_item_index(ui, auth as i64);
        self.mostrar_auth_pasta(ui, &config.auth);
        self.memHeadersPasta.set_text(
            ui,
            pares::escrever(config.headers.as_deref().unwrap_or_default(), ": "),
        );
        self.abrir_runner(ui, no);
        self.mostrar_ambiente_pasta(ui, no);
        self.mostrar_scripts(
            ui,
            true,
            config.pre_request_script.as_deref().unwrap_or(""),
            config.post_response_script.as_deref().unwrap_or(""),
        );
    }

    // Os campos da auth da pasta (herdar = o que a pasta de cima passa)
    pub(super) fn mostrar_auth_pasta(&self, ui: &mut Ui, auth: &Auth) {
        let dica = match auth.tipo.as_str() {
            "inherit" | "none" => "As requisições desta pasta usam a auth da pasta de cima (se houver).".to_string(),
            _ => "As requisições com Auth \"Herdar da pasta\" usam esta. Use {{variavel}} para o segredo.".to_string(),
        };
        mostrar_auth_em(ui, self.controles_pasta(), auth, &dica);
    }

    // Preenche o editor do workspace: ambientes, globais e histórico
    pub(super) fn abrir_workspace(&mut self, ui: &mut Ui, no: &No) {
        self.abrir_runner(ui, no);
        let config = no.workspace_config.clone().unwrap_or_default();
        let ativo = config.active_environment_id.clone();
        let editar = ativo.or_else(|| config.environments.first().map(|a| a.id.clone()));
        self.mostrar_ambiente_editado(ui, editar);
        self.memGlobais
            .set_text(ui, pares::escrever_variaveis(&self.data.banco.globals));
        self.encher_grade(ui, grade_variaveis::Nivel::Globais);
        self.mostrar_historico(ui);
        self.mostrar_cookies(ui);
        self.mostrar_resumo(ui, no);
    }

    // Os cartões do Resumo: itens na raiz, pastas, requisições, ambientes e histórico
    pub(super) fn mostrar_resumo(&mut self, ui: &mut Ui, no: &No) {
        let (raiz, pastas, reqs) = modelo::contar(no);
        let config = no.workspace_config.clone().unwrap_or_default();
        let historico = config.history.len();
        self.lblResumoRaiz.set_text(ui, raiz.to_string());
        self.lblResumoPastas.set_text(ui, pastas.to_string());
        self.lblResumoRequisicoes.set_text(ui, reqs.to_string());
        self.lblResumoAmbientes.set_text(ui, config.environments.len().to_string());
        self.lblResumoHistorico.set_text(ui, historico.to_string());
        let ativo = config
            .active_environment_id
            .as_ref()
            .and_then(|id| config.environments.iter().find(|a| &a.id == id))
            .map_or("nenhum".to_string(), |a| format!("\"{}\"", a.name));
        self.lblResumoAmbiente.set_text(ui, format!("Ambiente ativo: {ativo}."));
    }

    // O combo de cima: os ambientes do workspace do nó aberto e o ativo
    pub(super) fn mostrar_ambientes_do_workspace(&mut self, ui: &mut Ui) {
        let config = self
            .workspace_atual()
            .and_then(|w| w.workspace_config.clone())
            .unwrap_or_default();
        let mut nomes = vec!["Sem ambiente".to_string()];
        nomes.extend(config.environments.iter().map(|a| nome_ambiente(a)));
        self.data.ambientes_ids = config.environments.iter().map(|a| a.id.clone()).collect();
        let indice = config
            .active_environment_id
            .as_deref()
            .and_then(|id| self.data.ambientes_ids.iter().position(|a| a == id))
            .map_or(0, |i| i + 1);
        self.cmbAmbiente.set_items(ui, &nomes);
        self.cmbAmbiente.set_item_index(ui, indice as i64);
        self.cmbAmbiente
            .set_enabled(ui, self.workspace_atual().is_some());
    }

    // Mostra um ambiente no editor (nome e variáveis)
    pub(super) fn mostrar_ambiente_editado(&mut self, ui: &mut Ui, id: Option<String>) {
        let ambientes = self.ambientes();
        let nomes: Vec<String> = ambientes.iter().map(nome_ambiente).collect();
        let indice = id
            .as_deref()
            .and_then(|i| ambientes.iter().position(|a| a.id == i));
        let ambiente = indice.and_then(|i| ambientes.get(i)).cloned();
        self.data.ambiente_editado = ambiente.as_ref().map(|a| a.id.clone());
        self.cmbAmbienteEditar.set_items(ui, &nomes);
        self.cmbAmbienteEditar
            .set_item_index(ui, indice.map_or(-1, |i| i as i64));
        let tem = ambiente.is_some();
        self.edtNomeAmbiente.set_enabled(ui, tem);
        self.btnExcluirAmbiente.set_enabled(ui, tem);
        self.chkProducao.set_enabled(ui, tem);
        self.chkProducao
            .set_checked(ui, ambiente.as_ref().is_some_and(|a| a.e_producao()));
        let _ = ui.set_prop(self.memVariaveisAmbiente.id(), "read_only", !tem);
        self.edtNomeAmbiente.set_text(
            ui,
            ambiente
                .as_ref()
                .map(|a| a.name.clone())
                .unwrap_or_default(),
        );
        self.memVariaveisAmbiente.set_text(
            ui,
            ambiente
                .map(|a| pares::escrever_variaveis(&a.variables))
                .unwrap_or_default(),
        );
        self.encher_grade(ui, grade_variaveis::Nivel::Ambiente);
        self.btnNovaVarAmbiente.set_enabled(ui, tem);
        self.btnExcluirVarAmbiente.set_enabled(ui, tem);
        self.grdVarAmbiente.set_enabled(ui, tem);
    }

    // Os ambientes do workspace do nó aberto
    pub(super) fn ambientes(&self) -> Vec<Ambiente> {
        self.workspace_atual()
            .and_then(|w| w.workspace_config.as_ref())
            .map(|c| c.environments.clone())
            .unwrap_or_default()
    }

    // O ambiente em que o nó aberto roda (o da requisição, o da pasta ou o ativo do workspace)
    pub(super) fn ambiente_do_atual(&self) -> Option<Ambiente> {
        let id = self.data.atual.as_deref()?;
        montagem::ambiente_efetivo(&self.data.banco, id).map(|(a, _)| a)
    }

    // Altera o ambiente editado; diz se mudou
    pub(super) fn alterar_ambiente(&mut self, mudar: impl FnOnce(&mut Ambiente) -> bool) -> bool {
        let Some(id) = self.data.ambiente_editado.clone() else {
            return false;
        };
        self.workspace_atual_mut()
            .and_then(|w| w.workspace_config.as_mut())
            .and_then(|c| c.environments.iter_mut().find(|a| a.id == id))
            .is_some_and(mudar)
    }

    // #region Corpos dos eventos
    // Trocou o ambiente ativo
    pub(super) fn trocar_ambiente_ativo(&mut self, ui: &mut Ui) {
        let indice = self.cmbAmbiente.item_index(ui);
        let novo = usize::try_from(indice - 1)
            .ok()
            .and_then(|i| self.data.ambientes_ids.get(i))
            .cloned();
        let Some(config) = self
            .workspace_atual_mut()
            .and_then(|w| w.workspace_config.as_mut())
        else {
            return;
        };
        if troca(&mut config.active_environment_id, novo.clone()) {
            let nome = config
                .environments
                .iter()
                .find(|a| Some(&a.id) == novo.as_ref())
                .map_or("nenhum".to_string(), nome_ambiente);
            self.log(ui, &format!("Ambiente ativo: {nome}"));
            self.agendar_gravacao(ui);
            if let Some(r) = self.requisicao_atual().cloned() {
                self.mostrar_auth(ui, &r);
            }
            self.atualizar_faixa_producao(ui);
        }
    }

    // Cria um ambiente (o primeiro vira o ativo)
    pub(super) fn criar_ambiente(&mut self, ui: &mut Ui) {
        let numero = self.ambientes().len() + 1;
        let novo = Ambiente { production: None,
            id: modelo::novo_id(),
            name: format!("Ambiente {numero}"),
            variables: Vec::new(),
        };
        let id = novo.id.clone();
        let Some(config) = self.workspace_atual_mut().and_then(|w| {
            w.workspace_config
                .get_or_insert_with(Default::default)
                .into()
        }) else {
            return;
        };
        config.environments.push(novo);
        if config.active_environment_id.is_none() {
            config.active_environment_id = Some(id.clone());
        }
        self.gravar_agora(ui);
        self.mostrar_ambiente_editado(ui, Some(id));
        self.mostrar_ambientes_do_workspace(ui);
    }
    // #endregion
}
