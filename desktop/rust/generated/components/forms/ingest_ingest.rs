
/// O form frmIngest: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmIngest {
    pub form: Form,
    pub tmrProgresso: Timer,
    pub dlgPasta: OpenDialog,
    pub dlgSalvarTexto: SaveDialog,
    pub dlgSalvarResumo: SaveDialog,
    pub clpArea: Clipboard,
    pub pnlTopo: FlowLayout,
    pub btnEscolher: Button,
    pub btnCopiar: Button,
    pub btnSalvarTexto: Button,
    pub btnSalvarResumo: Button,
    pub lblSituacao: Label,
    pub pnlCaminho: Panel,
    pub edtCaminho: Edit,
    pub btnAbrirCaminho: Button,
    pub btnCancelar: Button,
    pub pnlResumo: Panel,
    pub lblResumo: Label,
    pub memResumo: CodeEditor,
    pub estVazio: EmptyState,
    pub memTexto: CodeEditor,
    pub data: super::ingest_ingest::Data,
}

/// Os componentes do frmIngest sem o estado, para o código fora dos handlers
/// (`FrmIngest::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmIngestComponents {
    pub form: Form,
    pub tmrProgresso: Timer,
    pub dlgPasta: OpenDialog,
    pub dlgSalvarTexto: SaveDialog,
    pub dlgSalvarResumo: SaveDialog,
    pub clpArea: Clipboard,
    pub pnlTopo: FlowLayout,
    pub btnEscolher: Button,
    pub btnCopiar: Button,
    pub btnSalvarTexto: Button,
    pub btnSalvarResumo: Button,
    pub lblSituacao: Label,
    pub pnlCaminho: Panel,
    pub edtCaminho: Edit,
    pub btnAbrirCaminho: Button,
    pub btnCancelar: Button,
    pub pnlResumo: Panel,
    pub lblResumo: Label,
    pub memResumo: CodeEditor,
    pub estVazio: EmptyState,
    pub memTexto: CodeEditor,
}

impl std::ops::Deref for FrmIngest {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmIngest {
    /// Monta a instância de um frmIngest recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            tmrProgresso: Timer { id: handles::resolve(ui, root, "tmrProgresso", "Timer", &mut problems) },
            dlgPasta: OpenDialog { id: handles::resolve(ui, root, "dlgPasta", "OpenDialog", &mut problems) },
            dlgSalvarTexto: SaveDialog { id: handles::resolve(ui, root, "dlgSalvarTexto", "SaveDialog", &mut problems) },
            dlgSalvarResumo: SaveDialog { id: handles::resolve(ui, root, "dlgSalvarResumo", "SaveDialog", &mut problems) },
            clpArea: Clipboard { id: handles::resolve(ui, root, "clpArea", "Clipboard", &mut problems) },
            pnlTopo: FlowLayout { id: handles::resolve(ui, root, "pnlTopo", "FlowLayout", &mut problems) },
            btnEscolher: Button { id: handles::resolve(ui, root, "btnEscolher", "Button", &mut problems) },
            btnCopiar: Button { id: handles::resolve(ui, root, "btnCopiar", "Button", &mut problems) },
            btnSalvarTexto: Button { id: handles::resolve(ui, root, "btnSalvarTexto", "Button", &mut problems) },
            btnSalvarResumo: Button { id: handles::resolve(ui, root, "btnSalvarResumo", "Button", &mut problems) },
            lblSituacao: Label { id: handles::resolve(ui, root, "lblSituacao", "Label", &mut problems) },
            pnlCaminho: Panel { id: handles::resolve(ui, root, "pnlCaminho", "Panel", &mut problems) },
            edtCaminho: Edit { id: handles::resolve(ui, root, "edtCaminho", "Edit", &mut problems) },
            btnAbrirCaminho: Button { id: handles::resolve(ui, root, "btnAbrirCaminho", "Button", &mut problems) },
            btnCancelar: Button { id: handles::resolve(ui, root, "btnCancelar", "Button", &mut problems) },
            pnlResumo: Panel { id: handles::resolve(ui, root, "pnlResumo", "Panel", &mut problems) },
            lblResumo: Label { id: handles::resolve(ui, root, "lblResumo", "Label", &mut problems) },
            memResumo: CodeEditor { id: handles::resolve(ui, root, "memResumo", "CodeEditor", &mut problems) },
            estVazio: EmptyState { id: handles::resolve(ui, root, "estVazio", "EmptyState", &mut problems) },
            memTexto: CodeEditor { id: handles::resolve(ui, root, "memTexto", "CodeEditor", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmIngest não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmIngestComponents {
            form: instance.form,
            tmrProgresso: instance.tmrProgresso,
            dlgPasta: instance.dlgPasta,
            dlgSalvarTexto: instance.dlgSalvarTexto,
            dlgSalvarResumo: instance.dlgSalvarResumo,
            clpArea: instance.clpArea,
            pnlTopo: instance.pnlTopo,
            btnEscolher: instance.btnEscolher,
            btnCopiar: instance.btnCopiar,
            btnSalvarTexto: instance.btnSalvarTexto,
            btnSalvarResumo: instance.btnSalvarResumo,
            lblSituacao: instance.lblSituacao,
            pnlCaminho: instance.pnlCaminho,
            edtCaminho: instance.edtCaminho,
            btnAbrirCaminho: instance.btnAbrirCaminho,
            btnCancelar: instance.btnCancelar,
            pnlResumo: instance.pnlResumo,
            lblResumo: instance.lblResumo,
            memResumo: instance.memResumo,
            estVazio: instance.estVazio,
            memTexto: instance.memTexto,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmIngest aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmIngest chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmIngestComponents> {
        ui.form_components(ui.find_path("frmIngest")?)
    }

    /// Cria o frmIngest (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmIngest")
    }

    /// Cria mais um frmIngest dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmIngest`, `frmIngest2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmIngestComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmIngest")?;
        let name = ui.free_name_in(parent, "frmIngest");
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

    /// Os componentes de uma instância do frmIngest (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmIngestComponents> {
        ui.form_components(root)
    }

    /// O frmIngest aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmIngest, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmIngest> {
        ui.form_instance(ui.find_path("frmIngest")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmIngest> {
        let form = ui.find_path("frmIngest")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnEscolher" => Some(self.btnEscolher),
            "btnCopiar" => Some(self.btnCopiar),
            "btnSalvarTexto" => Some(self.btnSalvarTexto),
            "btnSalvarResumo" => Some(self.btnSalvarResumo),
            "btnAbrirCaminho" => Some(self.btnAbrirCaminho),
            "btnCancelar" => Some(self.btnCancelar),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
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
            "memResumo" => Some(self.memResumo),
            "memTexto" => Some(self.memTexto),
            _ => None,
        }
    }

    /// O CodeEditor que disparou o evento (`None` se o `sender` não é um CodeEditor deste form).
    pub fn sender_as_code_editor(&self, ui: &Ui, sender: ComponentId) -> Option<CodeEditor> {
        self.find_code_editor(ui.name(sender)?)
    }

    /// O Edit deste form com o nome (`None` se não há um Edit com ele).
    pub fn find_edit(&self, name: &str) -> Option<Edit> {
        match name {
            "edtCaminho" => Some(self.edtCaminho),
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
            "pnlTopo" => Some(self.pnlTopo),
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
            "lblSituacao" => Some(self.lblSituacao),
            "lblResumo" => Some(self.lblResumo),
            _ => None,
        }
    }

    /// O Label que disparou o evento (`None` se o `sender` não é um Label deste form).
    pub fn sender_as_label(&self, ui: &Ui, sender: ComponentId) -> Option<Label> {
        self.find_label(ui.name(sender)?)
    }

    /// O OpenDialog deste form com o nome (`None` se não há um OpenDialog com ele).
    pub fn find_open_dialog(&self, name: &str) -> Option<OpenDialog> {
        match name {
            "dlgPasta" => Some(self.dlgPasta),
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
            "pnlCaminho" => Some(self.pnlCaminho),
            "pnlResumo" => Some(self.pnlResumo),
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
            "dlgSalvarTexto" => Some(self.dlgSalvarTexto),
            "dlgSalvarResumo" => Some(self.dlgSalvarResumo),
            _ => None,
        }
    }

    /// O SaveDialog que disparou o evento (`None` se o `sender` não é um SaveDialog deste form).
    pub fn sender_as_save_dialog(&self, ui: &Ui, sender: ComponentId) -> Option<SaveDialog> {
        self.find_save_dialog(ui.name(sender)?)
    }

    /// O Timer deste form com o nome (`None` se não há um Timer com ele).
    pub fn find_timer(&self, name: &str) -> Option<Timer> {
        match name {
            "tmrProgresso" => Some(self.tmrProgresso),
            _ => None,
        }
    }

    /// O Timer que disparou o evento (`None` se o `sender` não é um Timer deste form).
    pub fn sender_as_timer(&self, ui: &Ui, sender: ComponentId) -> Option<Timer> {
        self.find_timer(ui.name(sender)?)
    }
}
