
/// O form frmDiff: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmDiff {
    pub form: Form,
    pub clpArea: Clipboard,
    pub pnlOpcoes: Panel,
    pub chkEspacos: CheckBox,
    pub btnCopiar: Button,
    pub lblResumo: Label,
    pub pnlTextos: Panel,
    pub memAntigo: CodeEditor,
    pub memNovo: CodeEditor,
    pub memDiferenca: Memo,
    pub data: super::texto_diff::Data,
}

/// Os componentes do frmDiff sem o estado, para o código fora dos handlers
/// (`FrmDiff::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmDiffComponents {
    pub form: Form,
    pub clpArea: Clipboard,
    pub pnlOpcoes: Panel,
    pub chkEspacos: CheckBox,
    pub btnCopiar: Button,
    pub lblResumo: Label,
    pub pnlTextos: Panel,
    pub memAntigo: CodeEditor,
    pub memNovo: CodeEditor,
    pub memDiferenca: Memo,
}

impl std::ops::Deref for FrmDiff {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmDiff {
    /// Monta a instância de um frmDiff recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            clpArea: Clipboard { id: handles::resolve(ui, root, "clpArea", "Clipboard", &mut problems) },
            pnlOpcoes: Panel { id: handles::resolve(ui, root, "pnlOpcoes", "Panel", &mut problems) },
            chkEspacos: CheckBox { id: handles::resolve(ui, root, "chkEspacos", "CheckBox", &mut problems) },
            btnCopiar: Button { id: handles::resolve(ui, root, "btnCopiar", "Button", &mut problems) },
            lblResumo: Label { id: handles::resolve(ui, root, "lblResumo", "Label", &mut problems) },
            pnlTextos: Panel { id: handles::resolve(ui, root, "pnlTextos", "Panel", &mut problems) },
            memAntigo: CodeEditor { id: handles::resolve(ui, root, "memAntigo", "CodeEditor", &mut problems) },
            memNovo: CodeEditor { id: handles::resolve(ui, root, "memNovo", "CodeEditor", &mut problems) },
            memDiferenca: Memo { id: handles::resolve(ui, root, "memDiferenca", "Memo", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmDiff não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmDiffComponents {
            form: instance.form,
            clpArea: instance.clpArea,
            pnlOpcoes: instance.pnlOpcoes,
            chkEspacos: instance.chkEspacos,
            btnCopiar: instance.btnCopiar,
            lblResumo: instance.lblResumo,
            pnlTextos: instance.pnlTextos,
            memAntigo: instance.memAntigo,
            memNovo: instance.memNovo,
            memDiferenca: instance.memDiferenca,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmDiff aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmDiff chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmDiffComponents> {
        ui.form_components(ui.find_path("frmDiff")?)
    }

    /// Cria o frmDiff (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmDiff")
    }

    /// Cria mais um frmDiff dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmDiff`, `frmDiff2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmDiffComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmDiff")?;
        let name = ui.free_name_in(parent, "frmDiff");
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

    /// Os componentes de uma instância do frmDiff (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmDiffComponents> {
        ui.form_components(root)
    }

    /// O frmDiff aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmDiff, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmDiff> {
        ui.form_instance(ui.find_path("frmDiff")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmDiff> {
        let form = ui.find_path("frmDiff")?;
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

    /// O CheckBox deste form com o nome (`None` se não há um CheckBox com ele).
    pub fn find_check_box(&self, name: &str) -> Option<CheckBox> {
        match name {
            "chkEspacos" => Some(self.chkEspacos),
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
            "memAntigo" => Some(self.memAntigo),
            "memNovo" => Some(self.memNovo),
            _ => None,
        }
    }

    /// O CodeEditor que disparou o evento (`None` se o `sender` não é um CodeEditor deste form).
    pub fn sender_as_code_editor(&self, ui: &Ui, sender: ComponentId) -> Option<CodeEditor> {
        self.find_code_editor(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblResumo" => Some(self.lblResumo),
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
            "memDiferenca" => Some(self.memDiferenca),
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
            "pnlOpcoes" => Some(self.pnlOpcoes),
            "pnlTextos" => Some(self.pnlTextos),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }
}
