
/// O form frmTestesApi: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmTestesApi {
    pub form: Form,
    pub tmrDisco: Timer,
    pub tmrExecucao: Timer,
    pub dlgPasta: OpenDialog,
    pub dlgImportar: OpenDialog,
    pub dlgRelatorio: SaveDialog,
    pub clpArea: Clipboard,
    pub pnlBarra: FlowLayout,
    pub btnAbrirPasta: Button,
    pub cmbAmbiente: ComboBox,
    pub btnRodarTudo: Button,
    pub btnCancelar: Button,
    pub chkPararNaFalha: CheckBox,
    pub chkParalelo: CheckBox,
    pub lblResumo: Label,
    pub pnlSujo: Panel,
    pub pnlSujoBotoes: Panel,
    pub btnSujoSalvar: Button,
    pub btnSujoDescartar: Button,
    pub btnSujoCancelar: Button,
    pub lblSujo: Label,
    pub pnlSuites: Panel,
    pub pnlAcoesSuites: FlowLayout,
    pub btnNovaSuite: Button,
    pub btnImportar: Button,
    pub btnSegredo: Button,
    pub pnlSegredo: Panel,
    pub edtSegredoNome: Edit,
    pub edtSegredoValor: Edit,
    pub lblSegredoAviso: Label,
    pub btnSegredoGuardar: Button,
    pub btnSegredoFechar: Button,
    pub trvSuites: TreeView,
    pub edtQaCaminho: Edit,
    pub lblPasta: Label,
    pub splSuites: Splitter,
    pub estVazio: EmptyState,
    pub tabConteudo: TabControl,
    pub tabSuite: TabItem,
    pub pnlAcoesSuite: FlowLayout,
    pub btnSalvar: Button,
    pub btnRodarSuite: Button,
    pub btnRodarCaso: Button,
    pub lblEditor: Label,
    pub memSuite: CodeEditor,
    pub tabResultado: TabItem,
    pub pnlAcoesResultado: FlowLayout,
    pub btnExportar: Button,
    pub btnAceitarSnapshot: Button,
    pub btnCopiarResultado: Button,
    pub trvResultado: TreeView,
    pub splResultado: Splitter,
    pub memDetalhe: CodeEditor,
    pub tabHistorico: TabItem,
    pub lblHistorico: Label,
    pub lstHistorico: ListBox,
    pub data: super::testes_api_testes_api::Data,
}

/// Os componentes do frmTestesApi sem o estado, para o código fora dos handlers
/// (`FrmTestesApi::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmTestesApiComponents {
    pub form: Form,
    pub tmrDisco: Timer,
    pub tmrExecucao: Timer,
    pub dlgPasta: OpenDialog,
    pub dlgImportar: OpenDialog,
    pub dlgRelatorio: SaveDialog,
    pub clpArea: Clipboard,
    pub pnlBarra: FlowLayout,
    pub btnAbrirPasta: Button,
    pub cmbAmbiente: ComboBox,
    pub btnRodarTudo: Button,
    pub btnCancelar: Button,
    pub chkPararNaFalha: CheckBox,
    pub chkParalelo: CheckBox,
    pub lblResumo: Label,
    pub pnlSujo: Panel,
    pub pnlSujoBotoes: Panel,
    pub btnSujoSalvar: Button,
    pub btnSujoDescartar: Button,
    pub btnSujoCancelar: Button,
    pub lblSujo: Label,
    pub pnlSuites: Panel,
    pub pnlAcoesSuites: FlowLayout,
    pub btnNovaSuite: Button,
    pub btnImportar: Button,
    pub btnSegredo: Button,
    pub pnlSegredo: Panel,
    pub edtSegredoNome: Edit,
    pub edtSegredoValor: Edit,
    pub lblSegredoAviso: Label,
    pub btnSegredoGuardar: Button,
    pub btnSegredoFechar: Button,
    pub trvSuites: TreeView,
    pub edtQaCaminho: Edit,
    pub lblPasta: Label,
    pub splSuites: Splitter,
    pub estVazio: EmptyState,
    pub tabConteudo: TabControl,
    pub tabSuite: TabItem,
    pub pnlAcoesSuite: FlowLayout,
    pub btnSalvar: Button,
    pub btnRodarSuite: Button,
    pub btnRodarCaso: Button,
    pub lblEditor: Label,
    pub memSuite: CodeEditor,
    pub tabResultado: TabItem,
    pub pnlAcoesResultado: FlowLayout,
    pub btnExportar: Button,
    pub btnAceitarSnapshot: Button,
    pub btnCopiarResultado: Button,
    pub trvResultado: TreeView,
    pub splResultado: Splitter,
    pub memDetalhe: CodeEditor,
    pub tabHistorico: TabItem,
    pub lblHistorico: Label,
    pub lstHistorico: ListBox,
}

impl std::ops::Deref for FrmTestesApi {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmTestesApi {
    /// Monta a instância de um frmTestesApi recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            tmrDisco: Timer { id: handles::resolve(ui, root, "tmrDisco", "Timer", &mut problems) },
            tmrExecucao: Timer { id: handles::resolve(ui, root, "tmrExecucao", "Timer", &mut problems) },
            dlgPasta: OpenDialog { id: handles::resolve(ui, root, "dlgPasta", "OpenDialog", &mut problems) },
            dlgImportar: OpenDialog { id: handles::resolve(ui, root, "dlgImportar", "OpenDialog", &mut problems) },
            dlgRelatorio: SaveDialog { id: handles::resolve(ui, root, "dlgRelatorio", "SaveDialog", &mut problems) },
            clpArea: Clipboard { id: handles::resolve(ui, root, "clpArea", "Clipboard", &mut problems) },
            pnlBarra: FlowLayout { id: handles::resolve(ui, root, "pnlBarra", "FlowLayout", &mut problems) },
            btnAbrirPasta: Button { id: handles::resolve(ui, root, "btnAbrirPasta", "Button", &mut problems) },
            cmbAmbiente: ComboBox { id: handles::resolve(ui, root, "cmbAmbiente", "ComboBox", &mut problems) },
            btnRodarTudo: Button { id: handles::resolve(ui, root, "btnRodarTudo", "Button", &mut problems) },
            btnCancelar: Button { id: handles::resolve(ui, root, "btnCancelar", "Button", &mut problems) },
            chkPararNaFalha: CheckBox { id: handles::resolve(ui, root, "chkPararNaFalha", "CheckBox", &mut problems) },
            chkParalelo: CheckBox { id: handles::resolve(ui, root, "chkParalelo", "CheckBox", &mut problems) },
            lblResumo: Label { id: handles::resolve(ui, root, "lblResumo", "Label", &mut problems) },
            pnlSujo: Panel { id: handles::resolve(ui, root, "pnlSujo", "Panel", &mut problems) },
            pnlSujoBotoes: Panel { id: handles::resolve(ui, root, "pnlSujoBotoes", "Panel", &mut problems) },
            btnSujoSalvar: Button { id: handles::resolve(ui, root, "btnSujoSalvar", "Button", &mut problems) },
            btnSujoDescartar: Button { id: handles::resolve(ui, root, "btnSujoDescartar", "Button", &mut problems) },
            btnSujoCancelar: Button { id: handles::resolve(ui, root, "btnSujoCancelar", "Button", &mut problems) },
            lblSujo: Label { id: handles::resolve(ui, root, "lblSujo", "Label", &mut problems) },
            pnlSuites: Panel { id: handles::resolve(ui, root, "pnlSuites", "Panel", &mut problems) },
            pnlAcoesSuites: FlowLayout { id: handles::resolve(ui, root, "pnlAcoesSuites", "FlowLayout", &mut problems) },
            btnNovaSuite: Button { id: handles::resolve(ui, root, "btnNovaSuite", "Button", &mut problems) },
            btnImportar: Button { id: handles::resolve(ui, root, "btnImportar", "Button", &mut problems) },
            btnSegredo: Button { id: handles::resolve(ui, root, "btnSegredo", "Button", &mut problems) },
            pnlSegredo: Panel { id: handles::resolve(ui, root, "pnlSegredo", "Panel", &mut problems) },
            edtSegredoNome: Edit { id: handles::resolve(ui, root, "edtSegredoNome", "Edit", &mut problems) },
            edtSegredoValor: Edit { id: handles::resolve(ui, root, "edtSegredoValor", "Edit", &mut problems) },
            lblSegredoAviso: Label { id: handles::resolve(ui, root, "lblSegredoAviso", "Label", &mut problems) },
            btnSegredoGuardar: Button { id: handles::resolve(ui, root, "btnSegredoGuardar", "Button", &mut problems) },
            btnSegredoFechar: Button { id: handles::resolve(ui, root, "btnSegredoFechar", "Button", &mut problems) },
            trvSuites: TreeView { id: handles::resolve(ui, root, "trvSuites", "TreeView", &mut problems) },
            edtQaCaminho: Edit { id: handles::resolve(ui, root, "edtQaCaminho", "Edit", &mut problems) },
            lblPasta: Label { id: handles::resolve(ui, root, "lblPasta", "Label", &mut problems) },
            splSuites: Splitter { id: handles::resolve(ui, root, "splSuites", "Splitter", &mut problems) },
            estVazio: EmptyState { id: handles::resolve(ui, root, "estVazio", "EmptyState", &mut problems) },
            tabConteudo: TabControl { id: handles::resolve(ui, root, "tabConteudo", "TabControl", &mut problems) },
            tabSuite: TabItem { id: handles::resolve(ui, root, "tabSuite", "TabItem", &mut problems) },
            pnlAcoesSuite: FlowLayout { id: handles::resolve(ui, root, "pnlAcoesSuite", "FlowLayout", &mut problems) },
            btnSalvar: Button { id: handles::resolve(ui, root, "btnSalvar", "Button", &mut problems) },
            btnRodarSuite: Button { id: handles::resolve(ui, root, "btnRodarSuite", "Button", &mut problems) },
            btnRodarCaso: Button { id: handles::resolve(ui, root, "btnRodarCaso", "Button", &mut problems) },
            lblEditor: Label { id: handles::resolve(ui, root, "lblEditor", "Label", &mut problems) },
            memSuite: CodeEditor { id: handles::resolve(ui, root, "memSuite", "CodeEditor", &mut problems) },
            tabResultado: TabItem { id: handles::resolve(ui, root, "tabResultado", "TabItem", &mut problems) },
            pnlAcoesResultado: FlowLayout { id: handles::resolve(ui, root, "pnlAcoesResultado", "FlowLayout", &mut problems) },
            btnExportar: Button { id: handles::resolve(ui, root, "btnExportar", "Button", &mut problems) },
            btnAceitarSnapshot: Button { id: handles::resolve(ui, root, "btnAceitarSnapshot", "Button", &mut problems) },
            btnCopiarResultado: Button { id: handles::resolve(ui, root, "btnCopiarResultado", "Button", &mut problems) },
            trvResultado: TreeView { id: handles::resolve(ui, root, "trvResultado", "TreeView", &mut problems) },
            splResultado: Splitter { id: handles::resolve(ui, root, "splResultado", "Splitter", &mut problems) },
            memDetalhe: CodeEditor { id: handles::resolve(ui, root, "memDetalhe", "CodeEditor", &mut problems) },
            tabHistorico: TabItem { id: handles::resolve(ui, root, "tabHistorico", "TabItem", &mut problems) },
            lblHistorico: Label { id: handles::resolve(ui, root, "lblHistorico", "Label", &mut problems) },
            lstHistorico: ListBox { id: handles::resolve(ui, root, "lstHistorico", "ListBox", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmTestesApi não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmTestesApiComponents {
            form: instance.form,
            tmrDisco: instance.tmrDisco,
            tmrExecucao: instance.tmrExecucao,
            dlgPasta: instance.dlgPasta,
            dlgImportar: instance.dlgImportar,
            dlgRelatorio: instance.dlgRelatorio,
            clpArea: instance.clpArea,
            pnlBarra: instance.pnlBarra,
            btnAbrirPasta: instance.btnAbrirPasta,
            cmbAmbiente: instance.cmbAmbiente,
            btnRodarTudo: instance.btnRodarTudo,
            btnCancelar: instance.btnCancelar,
            chkPararNaFalha: instance.chkPararNaFalha,
            chkParalelo: instance.chkParalelo,
            lblResumo: instance.lblResumo,
            pnlSujo: instance.pnlSujo,
            pnlSujoBotoes: instance.pnlSujoBotoes,
            btnSujoSalvar: instance.btnSujoSalvar,
            btnSujoDescartar: instance.btnSujoDescartar,
            btnSujoCancelar: instance.btnSujoCancelar,
            lblSujo: instance.lblSujo,
            pnlSuites: instance.pnlSuites,
            pnlAcoesSuites: instance.pnlAcoesSuites,
            btnNovaSuite: instance.btnNovaSuite,
            btnImportar: instance.btnImportar,
            btnSegredo: instance.btnSegredo,
            pnlSegredo: instance.pnlSegredo,
            edtSegredoNome: instance.edtSegredoNome,
            edtSegredoValor: instance.edtSegredoValor,
            lblSegredoAviso: instance.lblSegredoAviso,
            btnSegredoGuardar: instance.btnSegredoGuardar,
            btnSegredoFechar: instance.btnSegredoFechar,
            trvSuites: instance.trvSuites,
            edtQaCaminho: instance.edtQaCaminho,
            lblPasta: instance.lblPasta,
            splSuites: instance.splSuites,
            estVazio: instance.estVazio,
            tabConteudo: instance.tabConteudo,
            tabSuite: instance.tabSuite,
            pnlAcoesSuite: instance.pnlAcoesSuite,
            btnSalvar: instance.btnSalvar,
            btnRodarSuite: instance.btnRodarSuite,
            btnRodarCaso: instance.btnRodarCaso,
            lblEditor: instance.lblEditor,
            memSuite: instance.memSuite,
            tabResultado: instance.tabResultado,
            pnlAcoesResultado: instance.pnlAcoesResultado,
            btnExportar: instance.btnExportar,
            btnAceitarSnapshot: instance.btnAceitarSnapshot,
            btnCopiarResultado: instance.btnCopiarResultado,
            trvResultado: instance.trvResultado,
            splResultado: instance.splResultado,
            memDetalhe: instance.memDetalhe,
            tabHistorico: instance.tabHistorico,
            lblHistorico: instance.lblHistorico,
            lstHistorico: instance.lstHistorico,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmTestesApi aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmTestesApi chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmTestesApiComponents> {
        ui.form_components(ui.find_path("frmTestesApi")?)
    }

    /// Cria o frmTestesApi (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmTestesApi")
    }

    /// Cria mais um frmTestesApi dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmTestesApi`, `frmTestesApi2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmTestesApiComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmTestesApi")?;
        let name = ui.free_name_in(parent, "frmTestesApi");
        if let Err(e) = ui.set_name(root, &name).and_then(|_| ui.set_parent(root, Some(parent))) {
            ui.free(root);
            return Err(e);
        }
        // Como o componente Frame: sem `fill` próprio, transparente (G05).
        if matches!(ui.get_prop(root, "fill"), Ok(aylis::prelude::PropValue::Null)) {
            let _ = ui.set_prop(root, "fill", aylis::prelude::Color::TRANSPARENT);
        }
        ui.form_components(root).ok_or(aylis::prelude::Error::InvalidId)
    }

    /// Os componentes de uma instância do frmTestesApi (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmTestesApiComponents> {
        ui.form_components(root)
    }

    /// O frmTestesApi aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmTestesApi, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmTestesApi> {
        ui.form_instance(ui.find_path("frmTestesApi")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmTestesApi> {
        let form = ui.find_path("frmTestesApi")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnAbrirPasta" => Some(self.btnAbrirPasta),
            "btnRodarTudo" => Some(self.btnRodarTudo),
            "btnCancelar" => Some(self.btnCancelar),
            "btnSujoSalvar" => Some(self.btnSujoSalvar),
            "btnSujoDescartar" => Some(self.btnSujoDescartar),
            "btnSujoCancelar" => Some(self.btnSujoCancelar),
            "btnNovaSuite" => Some(self.btnNovaSuite),
            "btnImportar" => Some(self.btnImportar),
            "btnSegredo" => Some(self.btnSegredo),
            "btnSegredoGuardar" => Some(self.btnSegredoGuardar),
            "btnSegredoFechar" => Some(self.btnSegredoFechar),
            "btnSalvar" => Some(self.btnSalvar),
            "btnRodarSuite" => Some(self.btnRodarSuite),
            "btnRodarCaso" => Some(self.btnRodarCaso),
            "btnExportar" => Some(self.btnExportar),
            "btnAceitarSnapshot" => Some(self.btnAceitarSnapshot),
            "btnCopiarResultado" => Some(self.btnCopiarResultado),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O CheckBox deste form com o nome (`None` se não há um CheckBox com ele).
    pub fn find_check_box(&self, name: &str) -> Option<CheckBox> {
        match name {
            "chkPararNaFalha" => Some(self.chkPararNaFalha),
            "chkParalelo" => Some(self.chkParalelo),
            _ => None,
        }
    }

    /// O CheckBox que disparou o evento (`None` se o `sender` não é um CheckBox deste form).
    pub fn sender_as_check_box(&self, ui: &Ui, sender: ComponentId) -> Option<CheckBox> {
        self.find_check_box(ui.name(sender)?)
    }

    /// O Clipboard deste form com o nome (`None` se não há um Clipboard com ele).
    pub fn find_clipboard(&self, name: &str) -> Option<Clipboard> {
        match name {
            "clpArea" => Some(self.clpArea),
            _ => None,
        }
    }

    /// O Clipboard que disparou o evento (`None` se o `sender` não é um Clipboard deste form).
    pub fn sender_as_clipboard(&self, ui: &Ui, sender: ComponentId) -> Option<Clipboard> {
        self.find_clipboard(ui.name(sender)?)
    }

    /// O CodeEditor deste form com o nome (`None` se não há um CodeEditor com ele).
    pub fn find_code_editor(&self, name: &str) -> Option<CodeEditor> {
        match name {
            "memSuite" => Some(self.memSuite),
            "memDetalhe" => Some(self.memDetalhe),
            _ => None,
        }
    }

    /// O CodeEditor que disparou o evento (`None` se o `sender` não é um CodeEditor deste form).
    pub fn sender_as_code_editor(&self, ui: &Ui, sender: ComponentId) -> Option<CodeEditor> {
        self.find_code_editor(ui.name(sender)?)
    }

    /// O ComboBox deste form com o nome (`None` se não há um ComboBox com ele).
    pub fn find_combo_box(&self, name: &str) -> Option<ComboBox> {
        match name {
            "cmbAmbiente" => Some(self.cmbAmbiente),
            _ => None,
        }
    }

    /// O ComboBox que disparou o evento (`None` se o `sender` não é um ComboBox deste form).
    pub fn sender_as_combo_box(&self, ui: &Ui, sender: ComponentId) -> Option<ComboBox> {
        self.find_combo_box(ui.name(sender)?)
    }

    /// O Edit deste form com o nome (`None` se não há um Edit com ele).
    pub fn find_edit(&self, name: &str) -> Option<Edit> {
        match name {
            "edtSegredoNome" => Some(self.edtSegredoNome),
            "edtSegredoValor" => Some(self.edtSegredoValor),
            "edtQaCaminho" => Some(self.edtQaCaminho),
            _ => None,
        }
    }

    /// O Edit que disparou o evento (`None` se o `sender` não é um Edit deste form).
    pub fn sender_as_edit(&self, ui: &Ui, sender: ComponentId) -> Option<Edit> {
        self.find_edit(ui.name(sender)?)
    }

    /// O EmptyState deste form com o nome (`None` se não há um EmptyState com ele).
    pub fn find_empty_state(&self, name: &str) -> Option<EmptyState> {
        match name {
            "estVazio" => Some(self.estVazio),
            _ => None,
        }
    }

    /// O EmptyState que disparou o evento (`None` se o `sender` não é um EmptyState deste form).
    pub fn sender_as_empty_state(&self, ui: &Ui, sender: ComponentId) -> Option<EmptyState> {
        self.find_empty_state(ui.name(sender)?)
    }

    /// O FlowLayout deste form com o nome (`None` se não há um FlowLayout com ele).
    pub fn find_flow_layout(&self, name: &str) -> Option<FlowLayout> {
        match name {
            "pnlBarra" => Some(self.pnlBarra),
            "pnlAcoesSuites" => Some(self.pnlAcoesSuites),
            "pnlAcoesSuite" => Some(self.pnlAcoesSuite),
            "pnlAcoesResultado" => Some(self.pnlAcoesResultado),
            _ => None,
        }
    }

    /// O FlowLayout que disparou o evento (`None` se o `sender` não é um FlowLayout deste form).
    pub fn sender_as_flow_layout(&self, ui: &Ui, sender: ComponentId) -> Option<FlowLayout> {
        self.find_flow_layout(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblResumo" => Some(self.lblResumo),
            "lblSujo" => Some(self.lblSujo),
            "lblSegredoAviso" => Some(self.lblSegredoAviso),
            "lblPasta" => Some(self.lblPasta),
            "lblEditor" => Some(self.lblEditor),
            "lblHistorico" => Some(self.lblHistorico),
            _ => None,
        }
    }

    /// O Label que disparou o evento (`None` se o `sender` não é um Label deste form).
    pub fn sender_as_label(&self, ui: &Ui, sender: ComponentId) -> Option<Label> {
        self.find_label(ui.name(sender)?)
    }

    /// O ListBox deste form com o nome (`None` se não há um ListBox com ele).
    pub fn find_list_box(&self, name: &str) -> Option<ListBox> {
        match name {
            "lstHistorico" => Some(self.lstHistorico),
            _ => None,
        }
    }

    /// O ListBox que disparou o evento (`None` se o `sender` não é um ListBox deste form).
    pub fn sender_as_list_box(&self, ui: &Ui, sender: ComponentId) -> Option<ListBox> {
        self.find_list_box(ui.name(sender)?)
    }

    /// O OpenDialog deste form com o nome (`None` se não há um OpenDialog com ele).
    pub fn find_open_dialog(&self, name: &str) -> Option<OpenDialog> {
        match name {
            "dlgPasta" => Some(self.dlgPasta),
            "dlgImportar" => Some(self.dlgImportar),
            _ => None,
        }
    }

    /// O OpenDialog que disparou o evento (`None` se o `sender` não é um OpenDialog deste form).
    pub fn sender_as_open_dialog(&self, ui: &Ui, sender: ComponentId) -> Option<OpenDialog> {
        self.find_open_dialog(ui.name(sender)?)
    }

    /// O Panel deste form com o nome (`None` se não há um Panel com ele).
    pub fn find_panel(&self, name: &str) -> Option<Panel> {
        match name {
            "pnlSujo" => Some(self.pnlSujo),
            "pnlSujoBotoes" => Some(self.pnlSujoBotoes),
            "pnlSuites" => Some(self.pnlSuites),
            "pnlSegredo" => Some(self.pnlSegredo),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }

    /// O SaveDialog deste form com o nome (`None` se não há um SaveDialog com ele).
    pub fn find_save_dialog(&self, name: &str) -> Option<SaveDialog> {
        match name {
            "dlgRelatorio" => Some(self.dlgRelatorio),
            _ => None,
        }
    }

    /// O SaveDialog que disparou o evento (`None` se o `sender` não é um SaveDialog deste form).
    pub fn sender_as_save_dialog(&self, ui: &Ui, sender: ComponentId) -> Option<SaveDialog> {
        self.find_save_dialog(ui.name(sender)?)
    }

    /// O Splitter deste form com o nome (`None` se não há um Splitter com ele).
    pub fn find_splitter(&self, name: &str) -> Option<Splitter> {
        match name {
            "splSuites" => Some(self.splSuites),
            "splResultado" => Some(self.splResultado),
            _ => None,
        }
    }

    /// O Splitter que disparou o evento (`None` se o `sender` não é um Splitter deste form).
    pub fn sender_as_splitter(&self, ui: &Ui, sender: ComponentId) -> Option<Splitter> {
        self.find_splitter(ui.name(sender)?)
    }

    /// O TabControl deste form com o nome (`None` se não há um TabControl com ele).
    pub fn find_tab_control(&self, name: &str) -> Option<TabControl> {
        match name {
            "tabConteudo" => Some(self.tabConteudo),
            _ => None,
        }
    }

    /// O TabControl que disparou o evento (`None` se o `sender` não é um TabControl deste form).
    pub fn sender_as_tab_control(&self, ui: &Ui, sender: ComponentId) -> Option<TabControl> {
        self.find_tab_control(ui.name(sender)?)
    }

    /// O TabItem deste form com o nome (`None` se não há um TabItem com ele).
    pub fn find_tab_item(&self, name: &str) -> Option<TabItem> {
        match name {
            "tabSuite" => Some(self.tabSuite),
            "tabResultado" => Some(self.tabResultado),
            "tabHistorico" => Some(self.tabHistorico),
            _ => None,
        }
    }

    /// O TabItem que disparou o evento (`None` se o `sender` não é um TabItem deste form).
    pub fn sender_as_tab_item(&self, ui: &Ui, sender: ComponentId) -> Option<TabItem> {
        self.find_tab_item(ui.name(sender)?)
    }

    /// O Timer deste form com o nome (`None` se não há um Timer com ele).
    pub fn find_timer(&self, name: &str) -> Option<Timer> {
        match name {
            "tmrDisco" => Some(self.tmrDisco),
            "tmrExecucao" => Some(self.tmrExecucao),
            _ => None,
        }
    }

    /// O Timer que disparou o evento (`None` se o `sender` não é um Timer deste form).
    pub fn sender_as_timer(&self, ui: &Ui, sender: ComponentId) -> Option<Timer> {
        self.find_timer(ui.name(sender)?)
    }

    /// O TreeView deste form com o nome (`None` se não há um TreeView com ele).
    pub fn find_tree_view(&self, name: &str) -> Option<TreeView> {
        match name {
            "trvSuites" => Some(self.trvSuites),
            "trvResultado" => Some(self.trvResultado),
            _ => None,
        }
    }

    /// O TreeView que disparou o evento (`None` se o `sender` não é um TreeView deste form).
    pub fn sender_as_tree_view(&self, ui: &Ui, sender: ComponentId) -> Option<TreeView> {
        self.find_tree_view(ui.name(sender)?)
    }
}
