
/// O form frmSenha: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmSenha {
    pub form: Form,
    pub clpArea: Clipboard,
    pub pnlGrupos: Panel,
    pub chkMinusculas: CheckBox,
    pub chkMaiusculas: CheckBox,
    pub chkNumeros: CheckBox,
    pub chkSimbolos: CheckBox,
    pub chkSemAmbiguos: CheckBox,
    pub pnlTamanho: FlowLayout,
    pub lblTamanho: Label,
    pub nbxTamanho: NumberBox,
    pub lblQuantidade: Label,
    pub nbxQuantidade: NumberBox,
    pub btnGerar: Button,
    pub btnCopiar: Button,
    pub lblForca: Label,
    pub memSenhas: Memo,
    pub data: super::geradores_senha::Data,
}

/// Os componentes do frmSenha sem o estado, para o código fora dos handlers
/// (`FrmSenha::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmSenhaComponents {
    pub form: Form,
    pub clpArea: Clipboard,
    pub pnlGrupos: Panel,
    pub chkMinusculas: CheckBox,
    pub chkMaiusculas: CheckBox,
    pub chkNumeros: CheckBox,
    pub chkSimbolos: CheckBox,
    pub chkSemAmbiguos: CheckBox,
    pub pnlTamanho: FlowLayout,
    pub lblTamanho: Label,
    pub nbxTamanho: NumberBox,
    pub lblQuantidade: Label,
    pub nbxQuantidade: NumberBox,
    pub btnGerar: Button,
    pub btnCopiar: Button,
    pub lblForca: Label,
    pub memSenhas: Memo,
}

impl std::ops::Deref for FrmSenha {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmSenha {
    /// Monta a instância de um frmSenha recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            clpArea: Clipboard { id: handles::resolve(ui, root, "clpArea", "Clipboard", &mut problems) },
            pnlGrupos: Panel { id: handles::resolve(ui, root, "pnlGrupos", "Panel", &mut problems) },
            chkMinusculas: CheckBox { id: handles::resolve(ui, root, "chkMinusculas", "CheckBox", &mut problems) },
            chkMaiusculas: CheckBox { id: handles::resolve(ui, root, "chkMaiusculas", "CheckBox", &mut problems) },
            chkNumeros: CheckBox { id: handles::resolve(ui, root, "chkNumeros", "CheckBox", &mut problems) },
            chkSimbolos: CheckBox { id: handles::resolve(ui, root, "chkSimbolos", "CheckBox", &mut problems) },
            chkSemAmbiguos: CheckBox { id: handles::resolve(ui, root, "chkSemAmbiguos", "CheckBox", &mut problems) },
            pnlTamanho: FlowLayout { id: handles::resolve(ui, root, "pnlTamanho", "FlowLayout", &mut problems) },
            lblTamanho: Label { id: handles::resolve(ui, root, "lblTamanho", "Label", &mut problems) },
            nbxTamanho: NumberBox { id: handles::resolve(ui, root, "nbxTamanho", "NumberBox", &mut problems) },
            lblQuantidade: Label { id: handles::resolve(ui, root, "lblQuantidade", "Label", &mut problems) },
            nbxQuantidade: NumberBox { id: handles::resolve(ui, root, "nbxQuantidade", "NumberBox", &mut problems) },
            btnGerar: Button { id: handles::resolve(ui, root, "btnGerar", "Button", &mut problems) },
            btnCopiar: Button { id: handles::resolve(ui, root, "btnCopiar", "Button", &mut problems) },
            lblForca: Label { id: handles::resolve(ui, root, "lblForca", "Label", &mut problems) },
            memSenhas: Memo { id: handles::resolve(ui, root, "memSenhas", "Memo", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmSenha não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmSenhaComponents {
            form: instance.form,
            clpArea: instance.clpArea,
            pnlGrupos: instance.pnlGrupos,
            chkMinusculas: instance.chkMinusculas,
            chkMaiusculas: instance.chkMaiusculas,
            chkNumeros: instance.chkNumeros,
            chkSimbolos: instance.chkSimbolos,
            chkSemAmbiguos: instance.chkSemAmbiguos,
            pnlTamanho: instance.pnlTamanho,
            lblTamanho: instance.lblTamanho,
            nbxTamanho: instance.nbxTamanho,
            lblQuantidade: instance.lblQuantidade,
            nbxQuantidade: instance.nbxQuantidade,
            btnGerar: instance.btnGerar,
            btnCopiar: instance.btnCopiar,
            lblForca: instance.lblForca,
            memSenhas: instance.memSenhas,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmSenha aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmSenha chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmSenhaComponents> {
        ui.form_components(ui.find_path("frmSenha")?)
    }

    /// Cria o frmSenha (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmSenha")
    }

    /// Cria mais um frmSenha dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmSenha`, `frmSenha2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmSenhaComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmSenha")?;
        let name = ui.free_name_in(parent, "frmSenha");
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

    /// Os componentes de uma instância do frmSenha (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmSenhaComponents> {
        ui.form_components(root)
    }

    /// O frmSenha aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmSenha, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmSenha> {
        ui.form_instance(ui.find_path("frmSenha")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmSenha> {
        let form = ui.find_path("frmSenha")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnGerar" => Some(self.btnGerar),
            "btnCopiar" => Some(self.btnCopiar),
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
            "chkMinusculas" => Some(self.chkMinusculas),
            "chkMaiusculas" => Some(self.chkMaiusculas),
            "chkNumeros" => Some(self.chkNumeros),
            "chkSimbolos" => Some(self.chkSimbolos),
            "chkSemAmbiguos" => Some(self.chkSemAmbiguos),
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

    /// O FlowLayout deste form com o nome (`None` se não há um FlowLayout com ele).
    pub fn find_flow_layout(&self, name: &str) -> Option<FlowLayout> {
        match name {
            "pnlTamanho" => Some(self.pnlTamanho),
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
            "lblTamanho" => Some(self.lblTamanho),
            "lblQuantidade" => Some(self.lblQuantidade),
            "lblForca" => Some(self.lblForca),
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
            "memSenhas" => Some(self.memSenhas),
            _ => None,
        }
    }

    /// O Memo que disparou o evento (`None` se o `sender` não é um Memo deste form).
    pub fn sender_as_memo(&self, ui: &Ui, sender: ComponentId) -> Option<Memo> {
        self.find_memo(ui.name(sender)?)
    }

    /// O NumberBox deste form com o nome (`None` se não há um NumberBox com ele).
    pub fn find_number_box(&self, name: &str) -> Option<NumberBox> {
        match name {
            "nbxTamanho" => Some(self.nbxTamanho),
            "nbxQuantidade" => Some(self.nbxQuantidade),
            _ => None,
        }
    }

    /// O NumberBox que disparou o evento (`None` se o `sender` não é um NumberBox deste form).
    pub fn sender_as_number_box(&self, ui: &Ui, sender: ComponentId) -> Option<NumberBox> {
        self.find_number_box(ui.name(sender)?)
    }

    /// O Panel deste form com o nome (`None` se não há um Panel com ele).
    pub fn find_panel(&self, name: &str) -> Option<Panel> {
        match name {
            "pnlGrupos" => Some(self.pnlGrupos),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }
}
