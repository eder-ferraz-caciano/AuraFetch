//! Tela do Banco de dados: o diagrama das tabelas lido do catálogo (só leitura), aberto de um
//! arquivo, importado de um `.sql` ou desenhado do zero, com DDL, dicionário e exportações.

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::FrmBanco;
use crate::modulos::banco::conexao::Conexao;

mod arquivos;
mod canvas;
mod conexao;
mod editar;
mod tabelas;

// #region Estado
/// O que sai pelo diálogo de exportar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Formato {
    Png,
    Svg,
    Pdf,
    Planilha,
    Json,
    DdlPostgres,
    DdlMysql,
}

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// O componente do diagrama (criado no primeiro `show`).
    canvas: Option<ComponentId>,
    /// A chave do layout salvo deste projeto ("" enquanto não tem onde salvar).
    projeto: String,
    /// As conexões salvas (sem senha).
    conexoes: Vec<Conexao>,
    /// Os ids na ordem do `lstTabelas`.
    lista: Vec<String>,
    /// O formato da exportação em andamento no diálogo.
    exportar: Option<Formato>,
    /// A tabela aberta no editor (`None`: nova).
    editando: Option<String>,
    /// O número da leitura atual: o resultado de uma leitura antiga é descartado.
    geracao: u64,
    /// O seletor de salvas foi mudado pelo código para este item: o `on_change` (que chega
    /// depois) não preenche os campos de novo.
    ignorar_salva: Option<i64>,
    /// A aba de onde se veio ao abrir o editor (o Voltar e o Esc retornam a ela).
    aba_anterior: Option<i64>,
    /// O tipo de banco mostrado nos campos (para saber de qual se trocou).
    tipo_anterior: Option<crate::modulos::banco::conexao::TipoBanco>,
    /// O campo Banco do outro lado (servidor ↔ arquivo SQLite) enquanto o tipo está trocado.
    banco_do_outro: String,
    /// Os estados anteriores do diagrama (Ctrl+Z) e os desfeitos (Ctrl+Shift+Z).
    desfazer: Vec<crate::modulos::banco::modelo::Diagrama>,
    refazer: Vec<crate::modulos::banco::modelo::Diagrama>,
    /// O diagrama como estava na última mudança registrada.
    ultimo: Option<crate::modulos::banco::modelo::Diagrama>,
    /// Há quantos segundos a leitura do schema está em andamento.
    segundos_lendo: u32,
    /// A ação esperando o "Confirmar" da barra de confirmação.
    pendente: Option<Pendente>,
    /// Uma exportação pesada (PNG, PDF, SVG, planilha) em segundo plano.
    exportando: bool,
    /// A leitura em andamento: a conexão, a senha (só na memória, até ela acabar) e o número
    /// da sessão no servidor, para encerrá-la se a leitura for abandonada.
    leitura: Option<(crate::modulos::banco::conexao::Conexao, String, std::sync::Arc<std::sync::Mutex<Option<i64>>>, Option<crate::modulos::banco::rele::Rele>)>,
    /// A sessão só leitura do Postgres lido (e o repasse dela), aberta enquanto o diagrama
    /// na tela é dele: o editor confere tipos e defaults no próprio servidor.
    validador: Option<(aylis::db::Db, Option<crate::modulos::banco::rele::Rele>)>,
}

/// O que a barra de confirmação vai fazer.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Pendente {
    Novo,
    Excluir(String),
    /// Esquecer a conexão salva deste índice (e a senha no chaveiro).
    Esquecer(usize),
}
// #endregion

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmBanco {
    // #region Abertura
    // Cria o diagrama na primeira vez e lê as conexões salvas
    pub fn frmBanco_show(&mut self, ui: &mut Ui, _sender: crate::generated::Form) {
        if self.data.canvas.is_none() {
            self.criar_canvas(ui);
            self.carregar_conexoes(ui);
            self.tipo_mudou(ui);
            self.preparar_qa(ui);
        }
    }

    // Desfaz a última mudança no diagrama
    pub fn btnDesfazer_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.desfazer(ui);
    }

    // Refaz o que foi desfeito
    pub fn btnRefazer_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.refazer(ui);
    }

    // Ctrl+Z e Ctrl+Shift+Z (ou Ctrl+Y) no diagrama; nos campos de texto, ficam com o campo
    pub fn frmBanco_keyDown(&mut self, ui: &mut Ui, _sender: crate::generated::Form, value: KeyEvent) -> Result<(), String> {
        // Esc fecha a confirmação de qualquer lugar da tela
        if value.key == Key::Escape && self.pnlConfirma.visible(ui) {
            self.fechar_confirmacao(ui);
            ui.suppress_key();
            return Ok(());
        }
        if !value.modifiers.ctrl || value.modifiers.alt {
            return Ok(());
        }
        let raiz = ui.root_of(self.form.id);
        let digitando = ui.focused(raiz).and_then(|f| ui.class_name(f)).is_some_and(|c| matches!(c, "Edit" | "Memo" | "CodeEditor"));
        if digitando {
            return Ok(());
        }
        let tratou = match value.key {
            Key::Char('z' | 'Z') if value.modifiers.shift => self.refazer(ui),
            Key::Char('y' | 'Y') => self.refazer(ui),
            Key::Char('z' | 'Z') => self.desfazer(ui),
            _ => return Ok(()),
        };
        let _ = tratou;
        ui.suppress_key();
        Ok(())
    }

    // Começar do zero: um diagrama vazio com uma tabela de exemplo no editor
    pub fn estVazio_action(&mut self, ui: &mut Ui, _sender: crate::generated::EmptyState) {
        self.novo_diagrama(ui);
    }

    // Novo diagrama em branco (desenhado à mão)
    pub fn btnNovo_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        match self.diagrama(ui).map(|d| d.tabelas.len()).unwrap_or(0) {
            0 => self.novo_diagrama(ui),
            n => self.pedir_confirmacao(ui, Pendente::Novo, &format!("Começar um diagrama novo? As {n} tabela(s) da tela saem (o que não foi salvo só volta com Ctrl+Z nesta sessão)."), "Começar do zero"),
        }
    }

    // Confirma a ação pendente
    pub fn btnConfirmaSim_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.confirmar(ui);
    }

    // Desiste da ação pendente
    pub fn btnConfirmaNao_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.fechar_confirmacao(ui);
    }

    // Esc na barra de confirmação desiste
    pub fn btnConfirmaSim_keyDown(&mut self, ui: &mut Ui, _sender: crate::generated::Button, value: KeyEvent) -> Result<(), String> {
        self.esc_fecha_confirmacao(ui, &value);
        Ok(())
    }

    // Esc na barra de confirmação desiste
    pub fn btnConfirmaNao_keyDown(&mut self, ui: &mut Ui, _sender: crate::generated::Button, value: KeyEvent) -> Result<(), String> {
        self.esc_fecha_confirmacao(ui, &value);
        Ok(())
    }
    // #endregion

    // #region Conexão
    // Troca de banco: porta padrão e o seletor de arquivo do SQLite
    pub fn cmbTipo_change(&mut self, ui: &mut Ui, _sender: crate::generated::ComboBox, _value: String) {
        self.tipo_mudou(ui);
    }

    // Escolhe o arquivo do SQLite
    pub fn btnEscolherSqlite_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        if let Some(caminho) = self.caminho_qa(ui) {
            self.edtBanco.set_text(ui, caminho);
            return;
        }
        self.dlgSqlite.execute(ui);
    }

    // O arquivo do SQLite escolhido vai para o campo do banco
    pub fn dlgSqlite_select(&mut self, ui: &mut Ui, _sender: crate::generated::OpenDialog, value: Vec<String>) {
        if let Some(caminho) = value.into_iter().next() {
            self.edtBanco.set_text(ui, caminho);
        }
    }

    // A porta é conferida enquanto se digita (o erro aparece no próprio campo)
    pub fn edtPorta_change(&mut self, ui: &mut Ui, _sender: crate::generated::Edit, value: String) {
        // Colar ou digitar por automação passa por fora do filtro: só os números ficam
        let numeros: String = value.chars().filter(char::is_ascii_digit).take(5).collect();
        if numeros != value {
            self.edtPorta.set_text(ui, numeros.clone());
        }
        let value = numeros;
        let erro = crate::modulos::banco::conexao::ler_porta(&value).err().unwrap_or_default();
        self.edtPorta.set_error(ui, if erro.is_empty() { String::new() } else { crate::modulos::banco::conexao::PORTA_CURTA.to_string() });
    }

    // Interrompe a leitura do schema (o servidor pode ter parado de responder)
    pub fn btnCancelarLeitura_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.cancelar_leitura(ui, "Leitura cancelada. O diagrama que estava na tela continua.");
    }

    // O relógio da leitura: depois do limite, desiste
    pub fn tmrLeitura_timer(&mut self, ui: &mut Ui, _sender: crate::generated::Timer) {
        self.conferir_leitura(ui);
    }

    // Lê o schema do banco em segundo plano (só leitura)
    pub fn btnLer_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.ler_schema(ui);
    }

    // Uma conexão salva preenche os campos (e a senha, se lembrada no chaveiro)
    pub fn cmbSalvas_change(&mut self, ui: &mut Ui, _sender: crate::generated::ComboBox, _value: String) {
        let indice = self.cmbSalvas.item_index(ui);
        if self.data.ignorar_salva.take() != Some(indice) {
            self.usar_salva(ui);
        }
    }

    // Esquece a conexão salva e a senha dela no chaveiro
    pub fn btnEsquecer_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let Some(indice) = usize::try_from(self.cmbSalvas.item_index(ui)).ok().filter(|i| *i < self.data.conexoes.len()) else {
            self.lblConexao.set_text(ui, "Escolha a conexão a esquecer.");
            return;
        };
        let c = &self.data.conexoes[indice];
        let rotulo = c.rotulo();
        // Só fala da senha se há uma guardada (SQLite e conexão salva sem senha não têm)
        let tem_senha = c.tipo != crate::modulos::banco::conexao::TipoBanco::Sqlite && matches!(crate::modulos::banco::conexao::ler_senha(c), Ok(Some(_)));
        let texto = if tem_senha { format!("Esquecer a conexão {rotulo}? A senha guardada no chaveiro também sai.") } else { format!("Esquecer a conexão {rotulo}?") };
        self.pedir_confirmacao(ui, Pendente::Esquecer(indice), &texto, "Esquecer");
    }
    // #endregion

    // #region Tabelas e filtros
    // O filtro por nome ou prefixo refaz a lista
    pub fn edtFiltro_change(&mut self, ui: &mut Ui, _sender: crate::generated::Edit, _value: String) {
        self.atualizar_lista(ui);
    }

    // O filtro por schema refaz a lista
    pub fn cmbSchema_change(&mut self, ui: &mut Ui, _sender: crate::generated::ComboBox, _value: String) {
        self.atualizar_lista(ui);
    }

    // Liga ou desliga as FKs inferidas pelo nome
    pub fn chkInferidas_change(&mut self, ui: &mut Ui, _sender: crate::generated::CheckBox, value: bool) {
        self.mudar_opcoes(ui, |o| o.mostrar_inferidas = value);
    }

    // Aceita plural e singular na inferência
    pub fn chkPlural_change(&mut self, ui: &mut Ui, _sender: crate::generated::CheckBox, value: bool) {
        self.mudar_opcoes(ui, |o| o.plural = value);
    }

    // Mostra o schema no título dos cards
    pub fn chkSchema_change(&mut self, ui: &mut Ui, _sender: crate::generated::CheckBox, value: bool) {
        self.mudar_opcoes(ui, |o| o.mostrar_schema = value);
    }

    // Esconde no diagrama as tabelas fora do filtro
    pub fn btnSoFiltradas_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.mostrar_so_filtradas(ui);
    }

    // Mostra todas as tabelas
    pub fn btnTodas_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.mostrar_todas(ui);
    }

    // Oculta ou mostra a tabela escolhida na lista
    pub fn btnOcultar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.alternar_oculta(ui);
    }

    // Mostra só as chaves (PK e FKs) da tabela escolhida, ou de todas sem escolha
    pub fn btnCompactar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.alternar_compacta(ui);
    }

    // Escolher na lista seleciona e centraliza a tabela no diagrama
    pub fn lstTabelas_change(&mut self, ui: &mut Ui, _sender: crate::generated::ListBox, _value: String) {
        let indice = self.lstTabelas.item_index(ui);
        if let Some(id) = usize::try_from(indice).ok().and_then(|i| self.data.lista.get(i)).cloned() {
            self.com_canvas(ui, |c| c.selecionar(Some(id.clone()), true));
            self.tabela_escolhida(ui, Some(id));
            self.mostrar_zoom(ui);
        }
    }
    // #endregion

    // #region Edição
    // Volta para a aba de onde o editor foi aberto
    pub fn btnVoltarAba_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.voltar_da_edicao(ui);
    }

    // Esc no nome da tabela volta para a aba de antes
    pub fn edtNomeTabela_keyDown(&mut self, ui: &mut Ui, _sender: crate::generated::Edit, value: KeyEvent) -> Result<(), String> {
        self.esc_volta(ui, &value);
        Ok(())
    }

    // Esc no texto dos campos volta para a aba de antes
    pub fn memColunas_keyDown(&mut self, ui: &mut Ui, _sender: crate::generated::CodeEditor, value: KeyEvent) -> Result<(), String> {
        self.esc_volta(ui, &value);
        Ok(())
    }

    // #region Confirmação
    // Mostra a barra com a pergunta; o foco vai para o Cancelar (Enter não apaga sem querer)
    pub(super) fn pedir_confirmacao(&mut self, ui: &mut Ui, acao: Pendente, pergunta: &str, botao: &str) {
        self.data.pendente = Some(acao);
        self.lblConfirma.set_text(ui, pergunta);
        self.btnConfirmaSim.set_text(ui, botao);
        // Sobreposta ao desenho, na largura dele: não empurra nem corta o resto da tela
        if let Some(area) = ui.bounds(self.pnlCanvas.id) {
            let _ = ui.set_prop(self.pnlConfirma.id, "width", (area.width - 24.0).max(320.0) as f64);
        }
        self.pnlConfirma.set_visible(ui, true);
        self.btnConfirmaNao.set_focus(ui);
    }

    // Faz a ação pendente
    fn confirmar(&mut self, ui: &mut Ui) {
        let acao = self.data.pendente.take();
        self.pnlConfirma.set_visible(ui, false);
        match acao {
            Some(Pendente::Novo) => self.novo_diagrama(ui),
            Some(Pendente::Excluir(id)) => {
                if self.data.editando.as_deref() == Some(id.as_str()) {
                    self.excluir_tabela(ui);
                }
            }
            Some(Pendente::Esquecer(indice)) => self.esquecer_salva(ui, indice),
            None => {}
        }
    }

    // Esconde a barra sem fazer nada
    pub(super) fn fechar_confirmacao(&mut self, ui: &mut Ui) {
        self.data.pendente = None;
        self.pnlConfirma.set_visible(ui, false);
        if let Some(id) = self.data.canvas {
            ui.set_focus(id);
        }
    }

    // Esc fecha a barra
    fn esc_fecha_confirmacao(&mut self, ui: &mut Ui, value: &KeyEvent) {
        if value.key == Key::Escape {
            self.fechar_confirmacao(ui);
            ui.suppress_key();
        }
    }
    // #endregion

    // Esc sai do editor sem aplicar
    fn esc_volta(&mut self, ui: &mut Ui, value: &KeyEvent) {
        if value.key == Key::Escape {
            self.voltar_da_edicao(ui);
            ui.suppress_key();
        }
    }

    // Grava a tabela do editor no diagrama
    pub fn btnAplicar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.aplicar_edicao(ui);
    }

    // Prepara o editor para uma tabela nova
    pub fn btnNovaTabela_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.nova_tabela(ui);
    }

    // Exclui a tabela aberta no editor
    pub fn btnExcluirTabela_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let Some(id) = self.data.editando.clone() else { return };
        let ligadas = self.diagrama(ui).map(|d| d.ligacoes.iter().filter(|l| l.de == id || l.para == id).count()).unwrap_or(0);
        let extra = if ligadas > 0 { format!(" e {ligadas} ligação(ões) dela") } else { String::new() };
        self.pedir_confirmacao(ui, Pendente::Excluir(id.clone()), &format!("Excluir a tabela {id}{extra} do diagrama? O banco não é alterado; Ctrl+Z desfaz."), "Excluir");
    }

    // Salva o DDL (CREATE TABLE) no dialeto escolhido
    pub fn btnDdl_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let formato = if self.cmbDialeto.item_index(ui) == 1 { Formato::DdlMysql } else { Formato::DdlPostgres };
        self.pedir_destino(ui, formato);
    }
    // #endregion

    // #region Arquivos
    // Abre um diagrama salvo (.json)
    pub fn btnAbrir_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        if let Some(caminho) = self.caminho_qa(ui) {
            self.abrir_arquivo(ui, &caminho);
            return;
        }
        self.dlgAbrir.execute(ui);
    }

    // Lê o diagrama escolhido
    pub fn dlgAbrir_select(&mut self, ui: &mut Ui, _sender: crate::generated::OpenDialog, value: Vec<String>) {
        if let Some(caminho) = value.into_iter().next() {
            self.abrir_arquivo(ui, &caminho);
        }
    }

    // Salva o diagrama em JSON (versionável)
    pub fn btnSalvar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.pedir_destino(ui, Formato::Json);
    }

    // Importa um DDL (.sql)
    pub fn btnImportarSql_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        if let Some(caminho) = self.caminho_qa(ui) {
            self.importar_sql(ui, &caminho);
            return;
        }
        self.dlgImportar.execute(ui);
    }

    // Lê o DDL escolhido
    pub fn dlgImportar_select(&mut self, ui: &mut Ui, _sender: crate::generated::OpenDialog, value: Vec<String>) {
        if let Some(caminho) = value.into_iter().next() {
            self.importar_sql(ui, &caminho);
        }
    }

    // Exporta a imagem em PNG
    pub fn btnPng_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.pedir_destino(ui, Formato::Png);
    }

    // Exporta o desenho em SVG
    pub fn btnSvg_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.pedir_destino(ui, Formato::Svg);
    }

    // Exporta em PDF (para imprimir)
    pub fn btnPdf_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.pedir_destino(ui, Formato::Pdf);
    }

    // Exporta o dicionário de dados em Excel
    pub fn btnExcel_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.pedir_destino(ui, Formato::Planilha);
    }

    // Grava a exportação pedida no arquivo escolhido
    pub fn dlgExportar_select(&mut self, ui: &mut Ui, _sender: crate::generated::SaveDialog, value: Vec<String>) {
        if let (Some(caminho), Some(formato)) = (value.into_iter().next(), self.data.exportar.take()) {
            self.exportar(ui, &caminho, formato);
        }
    }
    // #endregion

    // #region Vista
    // Afasta
    pub fn btnMenos_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.com_canvas(ui, |c| c.aproximar(1.0 / 1.25));
        self.mostrar_zoom(ui);
    }

    // Aproxima
    pub fn btnMais_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.com_canvas(ui, |c| c.aproximar(1.25));
        self.mostrar_zoom(ui);
    }

    // Enquadra todas as tabelas
    pub fn btnEnquadrar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.com_canvas(ui, |c| c.enquadrar());
        self.mostrar_zoom(ui);
    }

    // Layout automático (camadas pelas FKs) e enquadra
    pub fn btnOrganizar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.com_canvas(ui, |c| {
            c.alterar(crate::modulos::banco::layout::organizar);
            c.enquadrar();
        });
        self.salvar_visao(ui);
        self.mostrar_zoom(ui);
    }

    // A busca realça as tabelas que casam
    pub fn edtBusca_change(&mut self, ui: &mut Ui, _sender: crate::generated::Edit, value: String) {
        self.buscar(ui, &value);
    }

    // Enter na busca vai para a próxima tabela encontrada
    pub fn edtBusca_keyDown(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Edit,
        value: aylis::prelude::KeyEvent,
    ) -> Result<(), String> {
        if value.key == Key::Enter {
            self.proxima_encontrada(ui);
            ui.suppress_key();
        }
        Ok(())
    }
    // #endregion

    // #region Rolagem do painel Conexão
    // O controle que ganhou o foco (Tab) fica inteiro à vista na janela pequena
    pub fn controleConexao_enter(&mut self, ui: &mut Ui, sender: ComponentId) {
        let _ = aylis::prelude::handles::try_call(ui, self.scrConexao.id, "scroll_to", &[aylis::prelude::PropValue::Component(Some(sender))]);
    }
    // #endregion
}
