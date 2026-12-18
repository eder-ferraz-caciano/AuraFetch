
/// O form frmJsonYaml: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmJsonYaml {
    pub form: Form,
    pub clpArea: Clipboard,
    pub pnlOpcoes: Panel,
    pub cmbOperacao: ComboBox,
    pub btnCopiar: Button,
    pub lblInfo: Label,
    pub splDivisao: Splitter,
    pub memSaida: CodeEditor,
    pub memEntrada: CodeEditor,
    pub data: super::texto_jsonyaml::Data,
}

/// Os componentes do frmJsonYaml sem o estado, para o código fora dos handlers
/// (`FrmJsonYaml::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmJsonYamlComponents {
    pub form: Form,
    pub clpArea: Clipboard,
    pub pnlOpcoes: Panel,
    pub cmbOperacao: ComboBox,
    pub btnCopiar: Button,
    pub lblInfo: Label,
    pub splDivisao: Splitter,
    pub memSaida: CodeEditor,
    pub memEntrada: CodeEditor,
}

impl std::ops::Deref for FrmJsonYaml {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmJsonYaml {
    /// Monta a instância de um frmJsonYaml recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            clpArea: Clipboard { id: handles::resolve(ui, root, "clpArea", "Clipboard", &mut problems) },
            pnlOpcoes: Panel { id: handles::resolve(ui, root, "pnlOpcoes", "Panel", &mut problems) },
            cmbOperacao: ComboBox { id: handles::resolve(ui, root, "cmbOperacao", "ComboBox", &mut problems) },
            btnCopiar: Button { id: handles::resolve(ui, root, "btnCopiar", "Button", &mut problems) },
            lblInfo: Label { id: handles::resolve(ui, root, "lblInfo", "Label", &mut problems) },
            splDivisao: Splitter { id: handles::resolve(ui, root, "splDivisao", "Splitter", &mut problems) },
            memSaida: CodeEditor { id: handles::resolve(ui, root, "memSaida", "CodeEditor", &mut problems) },
            memEntrada: CodeEditor { id: handles::resolve(ui, root, "memEntrada", "CodeEditor", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmJsonYaml não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmJsonYamlComponents {
            form: instance.form,
            clpArea: instance.clpArea,
            pnlOpcoes: instance.pnlOpcoes,
            cmbOperacao: instance.cmbOperacao,
            btnCopiar: instance.btnCopiar,
            lblInfo: instance.lblInfo,
            splDivisao: instance.splDivisao,
            memSaida: instance.memSaida,
            memEntrada: instance.memEntrada,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmJsonYaml aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmJsonYaml chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmJsonYamlComponents> {
        ui.form_components(ui.find_path("frmJsonYaml")?)
    }

    /// Cria o frmJsonYaml (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmJsonYaml")
    }

    /// Cria mais um frmJsonYaml dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmJsonYaml`, `frmJsonYaml2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmJsonYamlComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmJsonYaml")?;
        let name = ui.free_name_in(parent, "frmJsonYaml");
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

    /// Os componentes de uma instância do frmJsonYaml (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmJsonYamlComponents> {
        ui.form_components(root)
    }

    /// O frmJsonYaml aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmJsonYaml, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmJsonYaml> {
        ui.form_instance(ui.find_path("frmJsonYaml")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmJsonYaml> {
        let form = ui.find_path("frmJsonYaml")?;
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

    /// O CodeEditor deste form com o nome (`None` se não há um CodeEditor com ele).
    pub fn find_code_editor(&self, name: &str) -> Option<CodeEditor> {
        match name {
            "memSaida" => Some(self.memSaida),
            "memEntrada" => Some(self.memEntrada),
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
            "cmbOperacao" => Some(self.cmbOperacao),
            _ => None,
        }
    }

    /// O ComboBox que disparou o evento (`None` se o `sender` não é um ComboBox deste form).
    pub fn sender_as_combo_box(&self, ui: &Ui, sender: ComponentId) -> Option<ComboBox> {
        self.find_combo_box(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblInfo" => Some(self.lblInfo),
            _ => None,
        }
    }

    /// O Label que disparou o evento (`None` se o `sender` não é um Label deste form).
    pub fn sender_as_label(&self, ui: &Ui, sender: ComponentId) -> Option<Label> {
        self.find_label(ui.name(sender)?)
    }

    /// O Panel deste form com o nome (`None` se não há um Panel com ele).
    pub fn find_panel(&self, name: &str) -> Option<Panel> {
        match name {
            "pnlOpcoes" => Some(self.pnlOpcoes),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }

    /// O Splitter deste form com o nome (`None` se não há um Splitter com ele).
    pub fn find_splitter(&self, name: &str) -> Option<Splitter> {
        match name {
            "splDivisao" => Some(self.splDivisao),
            _ => None,
        }
    }

    /// O Splitter que disparou o evento (`None` se o `sender` não é um Splitter deste form).
    pub fn sender_as_splitter(&self, ui: &Ui, sender: ComponentId) -> Option<Splitter> {
        self.find_splitter(ui.name(sender)?)
    }
}
