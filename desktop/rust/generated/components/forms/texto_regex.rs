
/// O form frmRegex: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmRegex {
    pub form: Form,
    pub pnlPadrao: Panel,
    pub edtPadrao: Edit,
    pub pnlFlags: FlowLayout,
    pub chkGlobal: CheckBox,
    pub chkCaixa: CheckBox,
    pub chkMultilinha: CheckBox,
    pub chkPonto: CheckBox,
    pub lblTotal: Label,
    pub memTexto: CodeEditor,
    pub pnlTroca: Panel,
    pub edtTroca: Edit,
    pub pnlResultados: Panel,
    pub memOcorrencias: Memo,
    pub memSubstituido: Memo,
    pub data: super::texto_regex::Data,
}

/// Os componentes do frmRegex sem o estado, para o código fora dos handlers
/// (`FrmRegex::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmRegexComponents {
    pub form: Form,
    pub pnlPadrao: Panel,
    pub edtPadrao: Edit,
    pub pnlFlags: FlowLayout,
    pub chkGlobal: CheckBox,
    pub chkCaixa: CheckBox,
    pub chkMultilinha: CheckBox,
    pub chkPonto: CheckBox,
    pub lblTotal: Label,
    pub memTexto: CodeEditor,
    pub pnlTroca: Panel,
    pub edtTroca: Edit,
    pub pnlResultados: Panel,
    pub memOcorrencias: Memo,
    pub memSubstituido: Memo,
}

impl std::ops::Deref for FrmRegex {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmRegex {
    /// Monta a instância de um frmRegex recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            pnlPadrao: Panel { id: handles::resolve(ui, root, "pnlPadrao", "Panel", &mut problems) },
            edtPadrao: Edit { id: handles::resolve(ui, root, "edtPadrao", "Edit", &mut problems) },
            pnlFlags: FlowLayout { id: handles::resolve(ui, root, "pnlFlags", "FlowLayout", &mut problems) },
            chkGlobal: CheckBox { id: handles::resolve(ui, root, "chkGlobal", "CheckBox", &mut problems) },
            chkCaixa: CheckBox { id: handles::resolve(ui, root, "chkCaixa", "CheckBox", &mut problems) },
            chkMultilinha: CheckBox { id: handles::resolve(ui, root, "chkMultilinha", "CheckBox", &mut problems) },
            chkPonto: CheckBox { id: handles::resolve(ui, root, "chkPonto", "CheckBox", &mut problems) },
            lblTotal: Label { id: handles::resolve(ui, root, "lblTotal", "Label", &mut problems) },
            memTexto: CodeEditor { id: handles::resolve(ui, root, "memTexto", "CodeEditor", &mut problems) },
            pnlTroca: Panel { id: handles::resolve(ui, root, "pnlTroca", "Panel", &mut problems) },
            edtTroca: Edit { id: handles::resolve(ui, root, "edtTroca", "Edit", &mut problems) },
            pnlResultados: Panel { id: handles::resolve(ui, root, "pnlResultados", "Panel", &mut problems) },
            memOcorrencias: Memo { id: handles::resolve(ui, root, "memOcorrencias", "Memo", &mut problems) },
            memSubstituido: Memo { id: handles::resolve(ui, root, "memSubstituido", "Memo", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmRegex não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmRegexComponents {
            form: instance.form,
            pnlPadrao: instance.pnlPadrao,
            edtPadrao: instance.edtPadrao,
            pnlFlags: instance.pnlFlags,
            chkGlobal: instance.chkGlobal,
            chkCaixa: instance.chkCaixa,
            chkMultilinha: instance.chkMultilinha,
            chkPonto: instance.chkPonto,
            lblTotal: instance.lblTotal,
            memTexto: instance.memTexto,
            pnlTroca: instance.pnlTroca,
            edtTroca: instance.edtTroca,
            pnlResultados: instance.pnlResultados,
            memOcorrencias: instance.memOcorrencias,
            memSubstituido: instance.memSubstituido,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmRegex aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmRegex chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmRegexComponents> {
        ui.form_components(ui.find_path("frmRegex")?)
    }

    /// Cria o frmRegex (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmRegex")
    }

    /// Cria mais um frmRegex dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmRegex`, `frmRegex2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmRegexComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmRegex")?;
        let name = ui.free_name_in(parent, "frmRegex");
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

    /// Os componentes de uma instância do frmRegex (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmRegexComponents> {
        ui.form_components(root)
    }

    /// O frmRegex aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmRegex, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmRegex> {
        ui.form_instance(ui.find_path("frmRegex")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmRegex> {
        let form = ui.find_path("frmRegex")?;
        ui.form_instance_mut(form)
    }

    /// O CheckBox deste form com o nome (`None` se não há um CheckBox com ele).
    pub fn find_check_box(&self, name: &str) -> Option<CheckBox> {
        match name {
            "chkGlobal" => Some(self.chkGlobal),
            "chkCaixa" => Some(self.chkCaixa),
            "chkMultilinha" => Some(self.chkMultilinha),
            "chkPonto" => Some(self.chkPonto),
            _ => None,
        }
    }

    /// O CheckBox que disparou o evento (`None` se o `sender` não é um CheckBox deste form).
    pub fn sender_as_check_box(&self, ui: &Ui, sender: ComponentId) -> Option<CheckBox> {
        self.find_check_box(ui.name(sender)?)
    }

    /// O CodeEditor deste form com o nome (`None` se não há um CodeEditor com ele).
    pub fn find_code_editor(&self, name: &str) -> Option<CodeEditor> {
        match name {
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
            "edtPadrao" => Some(self.edtPadrao),
            "edtTroca" => Some(self.edtTroca),
            _ => None,
        }
    }

    /// O Edit que disparou o evento (`None` se o `sender` não é um Edit deste form).
    pub fn sender_as_edit(&self, ui: &Ui, sender: ComponentId) -> Option<Edit> {
        self.find_edit(ui.name(sender)?)
    }

    /// O FlowLayout deste form com o nome (`None` se não há um FlowLayout com ele).
    pub fn find_flow_layout(&self, name: &str) -> Option<FlowLayout> {
        match name {
            "pnlFlags" => Some(self.pnlFlags),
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
            "lblTotal" => Some(self.lblTotal),
            _ => None,
        }
    }

    /// O Label que disparou o evento (`None` se o `sender` não é um Label deste form).
    pub fn sender_as_label(&self, ui: &Ui, sender: ComponentId) -> Option<Label> {
        self.find_label(ui.name(sender)?)
    }

    /// O Memo deste form com o nome (`None` se não há um Memo com ele).
    pub fn find_memo(&self, name: &str) -> Option<Memo> {
        match name {
            "memOcorrencias" => Some(self.memOcorrencias),
            "memSubstituido" => Some(self.memSubstituido),
            _ => None,
        }
    }

    /// O Memo que disparou o evento (`None` se o `sender` não é um Memo deste form).
    pub fn sender_as_memo(&self, ui: &Ui, sender: ComponentId) -> Option<Memo> {
        self.find_memo(ui.name(sender)?)
    }

    /// O Panel deste form com o nome (`None` se não há um Panel com ele).
    pub fn find_panel(&self, name: &str) -> Option<Panel> {
        match name {
            "pnlPadrao" => Some(self.pnlPadrao),
            "pnlTroca" => Some(self.pnlTroca),
            "pnlResultados" => Some(self.pnlResultados),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }
}
