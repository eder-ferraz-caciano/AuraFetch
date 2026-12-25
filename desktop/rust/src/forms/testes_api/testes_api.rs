//! Tela Testes de API: abre a pasta das suítes (YAML no repositório do projeto testado),
//! edita, roda um caso, uma suíte ou tudo, e mostra o resultado asserção por asserção.

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use aylis::prelude::handles::Handle;
#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::FrmTestesApi;
use crate::modulos::testes_api::execucao::{Execucao, ResultadoCaso};
use crate::modulos::testes_api::exibicao::{self, Alvo, Carregada};
use crate::modulos::testes_api::historico;

mod pasta;
mod qa;
mod rodar;
mod segredo;

// #region Estado
/// O estado da tela.
#[derive(Default)]
pub struct Data {
    /// A pasta aberta e as suítes dela.
    pasta: Option<PathBuf>,
    suites: Vec<Carregada>,
    /// O arquivo do buffer do editor (a única "suíte aberta": rótulo, árvore, Rodar e Salvar
    /// leem daqui; por caminho, porque a ordem da lista muda quando a pasta é relida).
    aberta: Option<PathBuf>,
    /// O Tab do editor: `escapou` (Esc antes: o próximo Tab sai), `tab_move` (Ctrl+M: o Tab
    /// sempre troca de controle, como no VS Code).
    escapou: bool,
    tab_move: bool,
    /// Os arquivos da pasta como estavam (caminho, data, tamanho): o timer vê mudança de fora.
    assinatura: Vec<(PathBuf, Option<std::time::SystemTime>, u64)>,
    /// O buffer veio de um rascunho de recuperação (o app morreu com mudança não salva).
    aviso_rascunho: bool,
    /// "Depois" na pergunta do rascunho órfão: não pergunta de novo até reabrir a pasta.
    orfaos_adiados: bool,
    /// O texto inteiro do rótulo do editor (o rótulo mostra o que cabe; a dica, tudo).
    rotulo_editor: String,
    /// Quando Suíte ou Importar criou o último arquivo (o clique duplo não cria dois).
    ultima_criacao: Option<f64>,
    /// Quando o 1º Cancelar foi clicado (um 2º colado nele não pula a limpeza).
    cancelou_em: Option<f64>,
    /// O aviso do último import (o que falta preencher), à vista enquanto a importada está aberta e intacta.
    aviso_import: Option<(PathBuf, String)>,
    /// O que espera a decisão Salvar / Descartar / Cancelar (editor com mudança não salva).
    pendente: Option<pasta::Pendente>,
    caso: Option<String>,
    /// O editor tem mudança não salva.
    sujo: bool,
    /// O texto da suíte como está no disco (o editor diferente disso é "não salvo"; o
    /// change chega adiado, então uma flag "carregando" não serviria).
    texto_salvo: String,
    /// A última execução (a da tela ou a escolhida no histórico).
    execucao: Option<Execucao>,
    /// Durante a execução: o sinal de cancelar e os casos já terminados.
    cancelar: Option<Arc<AtomicBool>>,
    /// O 2º Cancelar: para já, sem esperar a limpeza.
    forcar: Option<Arc<AtomicBool>>,
    andamento: Arc<Mutex<Vec<(String, ResultadoCaso)>>>,
    /// Cada execução é uma geração: o resultado de uma pasta antiga não vale.
    geracao: u64,
    historico: Vec<historico::Item>,
    /// O que rodou por último (o "Aceitar snapshots" repete).
    ultimo_pedido: Option<rodar::Pedido>,
}
// #endregion

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmTestesApi {
    // #region Abertura
    // Reabre a última pasta usada e o histórico
    pub fn frmTestesApi_show(&mut self, ui: &mut Ui, _sender: crate::generated::Form) {
        if self.data.pasta.is_none()
            && let Some(p) = pasta::ultima()
        {
            self.abrir_pasta(ui, p);
        }
        self.edtQaCaminho.set_visible(ui, qa::modo_qa());
        self.mostrar_historico(ui);
        self.mostrar_estado(ui);
    }

    // A coluna das suítes e a do resultado acompanham a largura
    pub fn frmTestesApi_resize(&mut self, ui: &mut Ui, _sender: crate::generated::Form) {
        if let Some(r) = ui.absolute_rect(self.form.id()) {
            let largura = r.width as f64;
            self.pnlSuites.set_width(ui, (largura * 0.28).clamp(210.0, 340.0));
            self.trvResultado.set_width(ui, (largura * 0.32).clamp(200.0, 420.0));
        }
    }

    // Ctrl+S salva a suíte; F5 roda tudo
    pub fn frmTestesApi_keyDown(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Form,
        value: KeyEvent,
    ) -> Result<(), String> {
        let ctrl = value.modifiers.ctrl || value.modifiers.meta;
        match value.key {
            Key::Char('s') if ctrl && self.data.aberta.is_some() => {
                self.salvar(ui);
                ui.suppress_key();
            }
            Key::F(5) if self.data.cancelar.is_none() && !self.data.suites.is_empty() => {
                self.rodar(ui, rodar::Pedido::default());
                ui.suppress_key();
            }
            _ => {}
        }
        Ok(())
    }
    // #endregion

    // #region Pasta e suítes
    // Escolhe a pasta das suítes
    pub fn btnAbrirPasta_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) -> Result<(), String> {
        match self.caminho_qa(ui) {
            Some(Some(c)) => self.abrir_pasta(ui, PathBuf::from(c)),
            Some(None) => {}
            None => self.dlgPasta.execute(ui),
        }
        Ok(())
    }

    // A pasta escolhida: carrega as suítes
    pub fn dlgPasta_select(&mut self, ui: &mut Ui, _sender: crate::generated::OpenDialog, value: Vec<String>) {
        if let Some(p) = value.into_iter().next() {
            self.abrir_pasta(ui, PathBuf::from(p));
        }
    }

    // Cria uma suíte de exemplo na pasta e abre no editor
    pub fn btnNovaSuite_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) -> Result<(), String> {
        self.nova_suite(ui);
        Ok(())
    }

    // Importar: OpenAPI, Swagger, Postman, Insomnia ou curl
    pub fn btnImportar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) -> Result<(), String> {
        match self.caminho_qa(ui) {
            Some(Some(c)) => self.importar(ui, PathBuf::from(c)),
            Some(None) => {}
            None => self.dlgImportar.execute(ui),
        }
        Ok(())
    }

    // O arquivo escolhido vira uma suíte nova na pasta
    pub fn dlgImportar_select(&mut self, ui: &mut Ui, _sender: crate::generated::OpenDialog, value: Vec<String>) {
        if let Some(p) = value.into_iter().next() {
            self.importar(ui, PathBuf::from(p));
        }
    }

    // Escolheu uma suíte ou um caso: abre no editor
    pub fn trvSuites_change(&mut self, ui: &mut Ui, _sender: crate::generated::TreeView, _value: String) {
        let data = ui
            .get::<TreeView>(self.trvSuites.id())
            .and_then(|t| t.selected().map(|n| n.data.clone()));
        match data.as_deref().and_then(exibicao::alvo) {
            Some(Alvo::Suite(i)) => self.abrir_suite(ui, i, None),
            Some(Alvo::Caso(i, nome)) => self.abrir_suite(ui, i, Some(nome)),
            None => {}
        }
    }
    // #endregion

    // #region Editor
    // Cada tecla confere o YAML (sem gravar)
    pub fn memSuite_change(&mut self, ui: &mut Ui, _sender: crate::generated::CodeEditor, value: String) {
        // Fins de linha e o \n final não contam (QA r5: "não salvo" ficava com o texto de volta igual)
        self.data.sujo = pasta::normalizar(&value) != pasta::normalizar(&self.data.texto_salvo);
        // O rascunho de recuperação acompanha o buffer (some quando volta a ser igual ao arquivo)
        // Durante a pergunta do rascunho, o arquivo dele guarda a base antiga (o disco de antes)
        if let Some(a) = &self.data.aberta
            && self.data.pendente != Some(pasta::Pendente::ConflitoRascunho)
        {
            if self.data.sujo {
                crate::modulos::testes_api::rascunho::gravar(a, &value, &self.data.texto_salvo);
            } else {
                crate::modulos::testes_api::rascunho::apagar(a);
            }
        }
        self.conferir_editor(ui, &value);
    }

    /// Fechar a janela com o editor sujo: pergunta Salvar / Descartar / Cancelar na tela
    /// (devolve se pode fechar já). O frmPrincipal chama no `on_close_query`.
    pub fn pedir_para_fechar(&mut self, ui: &mut Ui) -> bool {
        self.pedir_se_sujo(ui, pasta::Pendente::Fechar)
    }

    /// O editor tem mudança não salva.
    pub fn sujo(&self) -> bool {
        self.data.sujo
    }

    // Grava a suíte
    pub fn btnSalvar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) -> Result<(), String> {
        self.salvar(ui);
        Ok(())
    }
    // #endregion

    // #region Execução
    // Roda todas as suítes da pasta
    pub fn btnRodarTudo_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) -> Result<(), String> {
        self.rodar(ui, rodar::Pedido::default());
        Ok(())
    }

    // Roda a suíte aberta
    pub fn btnRodarSuite_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) -> Result<(), String> {
        self.rodar(ui, rodar::Pedido { suite: self.indice_aberta(), ..Default::default() });
        Ok(())
    }

    // Roda só o caso escolhido (com o preparo e a limpeza da suíte)
    pub fn btnRodarCaso_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) -> Result<(), String> {
        self.rodar(
            ui,
            rodar::Pedido { suite: self.indice_aberta(), caso: self.data.caso.clone(), ..Default::default() },
        );
        Ok(())
    }

    // 1º clique: como o Ctrl+C da linha de comando (desiste do pedido, pula o resto e roda a
    // limpeza); 2º clique: para já, sem a limpeza
    pub fn btnCancelar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) -> Result<(), String> {
        use std::sync::atomic::Ordering;
        let Some(c) = &self.data.cancelar else {
            return Ok(());
        };
        if !c.swap(true, Ordering::SeqCst) {
            self.data.cancelou_em = Some(ui.time());
            self.lblResumo.set_text(ui, "Cancelando: o resto é pulado e a limpeza (depois) roda… Clique de novo para parar já.");
        } else if self.data.cancelou_em.is_some_and(|t| ui.time() - t < 0.5) {
            // O clique duplo (QA r5: dois no mesmo instante pulavam a limpeza) conta como um só
        } else if let Some(f) = &self.data.forcar {
            f.store(true, Ordering::SeqCst);
            self.lblResumo.set_text(ui, "Parando já, sem a limpeza…");
            self.btnCancelar.set_enabled(ui, false);
        }
        Ok(())
    }

    // O andamento: quantos casos já rodaram e qual foi o último
    pub fn tmrExecucao_timer(&mut self, ui: &mut Ui, _sender: crate::generated::Timer) {
        self.mostrar_andamento(ui);
    }

    // Roda de novo gravando as respostas de agora como snapshot
    pub fn btnAceitarSnapshot_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) -> Result<(), String> {
        let mut pedido = self.data.ultimo_pedido.clone().unwrap_or_default();
        pedido.atualizar_snapshots = true;
        self.rodar(ui, pedido);
        Ok(())
    }

    // Trocar o ambiente só vale para a próxima execução
    pub fn cmbAmbiente_change(&mut self, ui: &mut Ui, _sender: crate::generated::ComboBox, _value: String) {
        self.mostrar_estado(ui);
    }
    // #endregion

    // #region Resultado
    // Escolheu um caso ou asserção do resultado: o detalhe à direita
    pub fn trvResultado_change(&mut self, ui: &mut Ui, _sender: crate::generated::TreeView, _value: String) {
        let data = ui
            .get::<TreeView>(self.trvResultado.id())
            .and_then(|t| t.selected().map(|n| n.data.clone()));
        if let (Some(d), Some(e)) = (data, &self.data.execucao) {
            let texto = exibicao::detalhe(e, &d);
            self.memDetalhe.set_text(ui, texto);
        }
    }

    // Salvar o relatório (HTML ou JUnit)
    pub fn btnExportar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) -> Result<(), String> {
        match self.caminho_qa(ui) {
            Some(Some(c)) => self.salvar_relatorio(ui, PathBuf::from(c)),
            Some(None) => {}
            None => self.dlgRelatorio.execute(ui),
        }
        Ok(())
    }

    // Grava o relatório no formato da extensão (.xml: JUnit; o resto: HTML)
    pub fn dlgRelatorio_select(&mut self, ui: &mut Ui, _sender: crate::generated::SaveDialog, value: String) {
        // O diálogo do sistema já perguntou se sobrescreve
        self.gravar_relatorio(ui, PathBuf::from(value));
    }

    // Copia o resumo em texto (o mesmo do terminal)
    pub fn btnCopiarResultado_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) -> Result<(), String> {
        if let Some(e) = &self.data.execucao {
            let texto = crate::modulos::testes_api::relatorio::texto(e, false);
            self.clpArea.copy_text(ui, &texto)?;
            crate::compartilhado::avisos::copiado(ui, &texto);
        }
        Ok(())
    }

    // Escolheu uma execução do histórico: mostra o resultado dela
    pub fn lstHistorico_change(&mut self, ui: &mut Ui, _sender: crate::generated::ListBox, _value: String) {
        let Some(item) = usize::try_from(self.lstHistorico.item_index(ui)).ok().and_then(|i| self.data.historico.get(i)) else {
            return;
        };
        match historico::ler(&item.arquivo) {
            Ok(e) => {
                self.mostrar_resultado(ui, e);
                self.tabConteudo.set_tab_index(ui, 1);
            }
            Err(e) => crate::compartilhado::avisos::erro(ui, "Histórico", &e),
        }
    }
    // #endregion

    // #region Segredos
    // Mostra os campos para guardar um segredo no chaveiro
    pub fn btnSegredo_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) -> Result<(), String> {
        let aberto = self.pnlSegredo.visible(ui);
        self.pnlSegredo.set_visible(ui, !aberto);
        if !aberto {
            self.edtSegredoNome.set_focus(ui);
        }
        Ok(())
    }

    // Guarda o segredo e limpa o valor da tela
    pub fn btnSegredoGuardar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) -> Result<(), String> {
        self.guardar_segredo(ui);
        Ok(())
    }

    // Enter no valor guarda
    pub fn edtSegredoValor_keyDown(&mut self, ui: &mut Ui, _sender: crate::generated::Edit, value: KeyEvent) -> Result<(), String> {
        crate::compartilhado::teclas::enter_clica(ui, &value, self.btnSegredoGuardar.id());
        Ok(())
    }

    // Fecha os campos do segredo (o valor digitado é apagado)
    pub fn btnSegredoFechar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) -> Result<(), String> {
        self.edtSegredoValor.set_text(ui, "");
        self.pnlSegredo.set_visible(ui, false);
        Ok(())
    }
    // #endregion

    // Cancelar: nada muda, o editor continua com o texto
    pub fn btnSujoCancelar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.decidir(ui, pasta::Decisao::Cancelar);
    }

    // Descartar: o texto não salvo some e a ação pedida segue
    pub fn btnSujoDescartar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.decidir(ui, pasta::Decisao::Descartar);
    }

    // Salvar: grava no arquivo do buffer (YAML inválido não grava e a ação espera)
    pub fn btnSujoSalvar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.decidir(ui, pasta::Decisao::Salvar);
    }

    /// `on_key_down`: `Err(mensagem)` recusa (o `?` repassa); `ui.suppress_key()` engole a tecla.
    // O Tab no editor de YAML: Esc e depois Tab sai dele; Ctrl+M liga e desliga o modo em que o
    // Tab sempre sai, como no VS Code (QA r4: o Tab prendia o teclado no editor)
    pub fn memSuite_keyDown(&mut self, ui: &mut Ui, _sender: crate::generated::CodeEditor, value: aylis::prelude::KeyEvent) -> Result<(), String> {
        let ctrl = value.modifiers.ctrl || value.modifiers.meta;
        let escapou = std::mem::take(&mut self.data.escapou);
        match value.key {
            Key::Escape => self.data.escapou = true,
            Key::Char('m') if ctrl => {
                self.data.tab_move = !self.data.tab_move;
                let aviso = if self.data.tab_move {
                    "Tab troca de controle (Ctrl+M volta a inserir tabulação)"
                } else {
                    "Tab insere tabulação no editor (Esc e Tab, ou Ctrl+M, para sair)"
                };
                crate::compartilhado::avisos::sucesso(ui, "Tecla Tab", aviso);
                ui.suppress_key();
            }
            Key::Tab if !ctrl && (escapou || self.data.tab_move) => {
                let raiz = ui.root_of(self.form.id());
                ui.focus_next(raiz, !value.modifiers.shift);
                ui.suppress_key();
            }
            _ => {}
        }
        Ok(())
    }

    // A cada 2 s: a pasta mudou por fora (outro programa)? Relê a árvore e o buffer
    // A barra de ações mudou de largura: o rótulo e os botões Rodar usam o espaço novo
    pub fn pnlAcoesSuite_resize(&mut self, ui: &mut Ui, _sender: crate::generated::FlowLayout) {
        self.ajustar_rotulos(ui);
    }

    pub fn tmrDisco_timer(&mut self, ui: &mut Ui, _sender: crate::generated::Timer) {
        self.conferir_disco(ui);
    }
}
