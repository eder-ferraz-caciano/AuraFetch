
/// O form frmJwt: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmJwt {
    pub form: Form,
    pub clpArea: Clipboard,
    pub pnlToken: Panel,
    pub memToken: Memo,
    pub pnlSegredo: Panel,
    pub edtSegredo: Edit,
    pub cmbAlgoritmo: ComboBox,
    pub btnAssinar: Button,
    pub btnCopiar: Button,
    pub lblSituacao: Label,
    pub pnlPartes: Panel,
    pub pnlCabecalhoDatas: Panel,
    pub memDatas: Memo,
    pub memCabecalho: CodeEditor,
    pub memPayload: CodeEditor,
    pub data: super::validacao_jwt::Data,
}

/// Os componentes do frmJwt sem o estado, para o código fora dos handlers
/// (`FrmJwt::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmJwtComponents {
    pub form: Form,
    pub clpArea: Clipboard,
    pub pnlToken: Panel,
    pub memToken: Memo,
    pub pnlSegredo: Panel,
    pub edtSegredo: Edit,
    pub cmbAlgoritmo: ComboBox,
    pub btnAssinar: Button,
    pub btnCopiar: Button,
    pub lblSituacao: Label,
    pub pnlPartes: Panel,
    pub pnlCabecalhoDatas: Panel,
    pub memDatas: Memo,
    pub memCabecalho: CodeEditor,
    pub memPayload: CodeEditor,
}

impl std::ops::Deref for FrmJwt {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmJwt {
    /// Monta a instância de um frmJwt recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            clpArea: Clipboard { id: handles::resolve(ui, root, "clpArea", "Clipboard", &mut problems) },
            pnlToken: Panel { id: handles::resolve(ui, root, "pnlToken", "Panel", &mut problems) },
            memToken: Memo { id: handles::resolve(ui, root, "memToken", "Memo", &mut problems) },
            pnlSegredo: Panel { id: handles::resolve(ui, root, "pnlSegredo", "Panel", &mut problems) },
            edtSegredo: Edit { id: handles::resolve(ui, root, "edtSegredo", "Edit", &mut problems) },
            cmbAlgoritmo: ComboBox { id: handles::resolve(ui, root, "cmbAlgoritmo", "ComboBox", &mut problems) },
            btnAssinar: Button { id: handles::resolve(ui, root, "btnAssinar", "Button", &mut problems) },
            btnCopiar: Button { id: handles::resolve(ui, root, "btnCopiar", "Button", &mut problems) },
            lblSituacao: Label { id: handles::resolve(ui, root, "lblSituacao", "Label", &mut problems) },
            pnlPartes: Panel { id: handles::resolve(ui, root, "pnlPartes", "Panel", &mut problems) },
            pnlCabecalhoDatas: Panel { id: handles::resolve(ui, root, "pnlCabecalhoDatas", "Panel", &mut problems) },
            memDatas: Memo { id: handles::resolve(ui, root, "memDatas", "Memo", &mut problems) },
            memCabecalho: CodeEditor { id: handles::resolve(ui, root, "memCabecalho", "CodeEditor", &mut problems) },
            memPayload: CodeEditor { id: handles::resolve(ui, root, "memPayload", "CodeEditor", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmJwt não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmJwtComponents {
            form: instance.form,
            clpArea: instance.clpArea,
            pnlToken: instance.pnlToken,
            memToken: instance.memToken,
            pnlSegredo: instance.pnlSegredo,
            edtSegredo: instance.edtSegredo,
            cmbAlgoritmo: instance.cmbAlgoritmo,
            btnAssinar: instance.btnAssinar,
            btnCopiar: instance.btnCopiar,
            lblSituacao: instance.lblSituacao,
            pnlPartes: instance.pnlPartes,
            pnlCabecalhoDatas: instance.pnlCabecalhoDatas,
            memDatas: instance.memDatas,
            memCabecalho: instance.memCabecalho,
            memPayload: instance.memPayload,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmJwt aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmJwt chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmJwtComponents> {
        ui.form_components(ui.find_path("frmJwt")?)
    }

    /// Cria o frmJwt (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmJwt")
    }

    /// Cria mais um frmJwt dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmJwt`, `frmJwt2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmJwtComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmJwt")?;
        let name = ui.free_name_in(parent, "frmJwt");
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

    /// Os componentes de uma instância do frmJwt (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmJwtComponents> {
        ui.form_components(root)
    }

    /// O frmJwt aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmJwt, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmJwt> {
        ui.form_instance(ui.find_path("frmJwt")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmJwt> {
        let form = ui.find_path("frmJwt")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnAssinar" => Some(self.btnAssinar),
            "btnCopiar" => Some(self.btnCopiar),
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
            "memCabecalho" => Some(self.memCabecalho),
            "memPayload" => Some(self.memPayload),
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
            "cmbAlgoritmo" => Some(self.cmbAlgoritmo),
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
            "edtSegredo" => Some(self.edtSegredo),
            _ => None,
        }
    }

    /// O Edit que disparou o evento (`None` se o `sender` não é um Edit deste form).
    pub fn sender_as_edit(&self, ui: &Ui, sender: ComponentId) -> Option<Edit> {
        self.find_edit(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblSituacao" => Some(self.lblSituacao),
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
            "memToken" => Some(self.memToken),
            "memDatas" => Some(self.memDatas),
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
            "pnlToken" => Some(self.pnlToken),
            "pnlSegredo" => Some(self.pnlSegredo),
            "pnlPartes" => Some(self.pnlPartes),
            "pnlCabecalhoDatas" => Some(self.pnlCabecalhoDatas),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }
}
