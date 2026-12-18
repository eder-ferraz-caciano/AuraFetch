
/// O form frmCron: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmCron {
    pub form: Form,
    pub clpArea: Clipboard,
    pub pnlExpressao: Panel,
    pub edtExpressao: Edit,
    pub cmbAtalhos: ComboBox,
    pub btnCopiar: Button,
    pub lblDescricao: Label,
    pub lblProximas: Label,
    pub memProximas: Memo,
    pub data: super::validacao_cron::Data,
}

/// Os componentes do frmCron sem o estado, para o código fora dos handlers
/// (`FrmCron::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmCronComponents {
    pub form: Form,
    pub clpArea: Clipboard,
    pub pnlExpressao: Panel,
    pub edtExpressao: Edit,
    pub cmbAtalhos: ComboBox,
    pub btnCopiar: Button,
    pub lblDescricao: Label,
    pub lblProximas: Label,
    pub memProximas: Memo,
}

impl std::ops::Deref for FrmCron {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmCron {
    /// Monta a instância de um frmCron recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            clpArea: Clipboard { id: handles::resolve(ui, root, "clpArea", "Clipboard", &mut problems) },
            pnlExpressao: Panel { id: handles::resolve(ui, root, "pnlExpressao", "Panel", &mut problems) },
            edtExpressao: Edit { id: handles::resolve(ui, root, "edtExpressao", "Edit", &mut problems) },
            cmbAtalhos: ComboBox { id: handles::resolve(ui, root, "cmbAtalhos", "ComboBox", &mut problems) },
            btnCopiar: Button { id: handles::resolve(ui, root, "btnCopiar", "Button", &mut problems) },
            lblDescricao: Label { id: handles::resolve(ui, root, "lblDescricao", "Label", &mut problems) },
            lblProximas: Label { id: handles::resolve(ui, root, "lblProximas", "Label", &mut problems) },
            memProximas: Memo { id: handles::resolve(ui, root, "memProximas", "Memo", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmCron não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmCronComponents {
            form: instance.form,
            clpArea: instance.clpArea,
            pnlExpressao: instance.pnlExpressao,
            edtExpressao: instance.edtExpressao,
            cmbAtalhos: instance.cmbAtalhos,
            btnCopiar: instance.btnCopiar,
            lblDescricao: instance.lblDescricao,
            lblProximas: instance.lblProximas,
            memProximas: instance.memProximas,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmCron aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmCron chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmCronComponents> {
        ui.form_components(ui.find_path("frmCron")?)
    }

    /// Cria o frmCron (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmCron")
    }

    /// Cria mais um frmCron dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmCron`, `frmCron2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmCronComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmCron")?;
        let name = ui.free_name_in(parent, "frmCron");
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

    /// Os componentes de uma instância do frmCron (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmCronComponents> {
        ui.form_components(root)
    }

    /// O frmCron aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmCron, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmCron> {
        ui.form_instance(ui.find_path("frmCron")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmCron> {
        let form = ui.find_path("frmCron")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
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

    /// O ComboBox deste form com o nome (`None` se não há um ComboBox com ele).
    pub fn find_combo_box(&self, name: &str) -> Option<ComboBox> {
        match name {
            "cmbAtalhos" => Some(self.cmbAtalhos),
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
            "edtExpressao" => Some(self.edtExpressao),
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
            "lblDescricao" => Some(self.lblDescricao),
            "lblProximas" => Some(self.lblProximas),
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
            "memProximas" => Some(self.memProximas),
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
            "pnlExpressao" => Some(self.pnlExpressao),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }
}
