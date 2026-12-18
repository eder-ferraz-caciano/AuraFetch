
/// O form frmUuid: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmUuid {
    pub form: Form,
    pub clpArea: Clipboard,
    pub pnlOpcoes: FlowLayout,
    pub cmbVersao: ComboBox,
    pub nbxQuantidade: NumberBox,
    pub chkMaiusculas: CheckBox,
    pub chkSemHifens: CheckBox,
    pub btnGerar: Button,
    pub btnCopiar: Button,
    pub memUuids: Memo,
    pub data: super::geradores_uuid::Data,
}

/// Os componentes do frmUuid sem o estado, para o código fora dos handlers
/// (`FrmUuid::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmUuidComponents {
    pub form: Form,
    pub clpArea: Clipboard,
    pub pnlOpcoes: FlowLayout,
    pub cmbVersao: ComboBox,
    pub nbxQuantidade: NumberBox,
    pub chkMaiusculas: CheckBox,
    pub chkSemHifens: CheckBox,
    pub btnGerar: Button,
    pub btnCopiar: Button,
    pub memUuids: Memo,
}

impl std::ops::Deref for FrmUuid {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmUuid {
    /// Monta a instância de um frmUuid recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            clpArea: Clipboard { id: handles::resolve(ui, root, "clpArea", "Clipboard", &mut problems) },
            pnlOpcoes: FlowLayout { id: handles::resolve(ui, root, "pnlOpcoes", "FlowLayout", &mut problems) },
            cmbVersao: ComboBox { id: handles::resolve(ui, root, "cmbVersao", "ComboBox", &mut problems) },
            nbxQuantidade: NumberBox { id: handles::resolve(ui, root, "nbxQuantidade", "NumberBox", &mut problems) },
            chkMaiusculas: CheckBox { id: handles::resolve(ui, root, "chkMaiusculas", "CheckBox", &mut problems) },
            chkSemHifens: CheckBox { id: handles::resolve(ui, root, "chkSemHifens", "CheckBox", &mut problems) },
            btnGerar: Button { id: handles::resolve(ui, root, "btnGerar", "Button", &mut problems) },
            btnCopiar: Button { id: handles::resolve(ui, root, "btnCopiar", "Button", &mut problems) },
            memUuids: Memo { id: handles::resolve(ui, root, "memUuids", "Memo", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmUuid não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmUuidComponents {
            form: instance.form,
            clpArea: instance.clpArea,
            pnlOpcoes: instance.pnlOpcoes,
            cmbVersao: instance.cmbVersao,
            nbxQuantidade: instance.nbxQuantidade,
            chkMaiusculas: instance.chkMaiusculas,
            chkSemHifens: instance.chkSemHifens,
            btnGerar: instance.btnGerar,
            btnCopiar: instance.btnCopiar,
            memUuids: instance.memUuids,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmUuid aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmUuid chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmUuidComponents> {
        ui.form_components(ui.find_path("frmUuid")?)
    }

    /// Cria o frmUuid (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmUuid")
    }

    /// Cria mais um frmUuid dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmUuid`, `frmUuid2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmUuidComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmUuid")?;
        let name = ui.free_name_in(parent, "frmUuid");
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

    /// Os componentes de uma instância do frmUuid (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmUuidComponents> {
        ui.form_components(root)
    }

    /// O frmUuid aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmUuid, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmUuid> {
        ui.form_instance(ui.find_path("frmUuid")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmUuid> {
        let form = ui.find_path("frmUuid")?;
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
            "chkMaiusculas" => Some(self.chkMaiusculas),
            "chkSemHifens" => Some(self.chkSemHifens),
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

    /// O ComboBox deste form com o nome (`None` se não há um ComboBox com ele).
    pub fn find_combo_box(&self, name: &str) -> Option<ComboBox> {
        match name {
            "cmbVersao" => Some(self.cmbVersao),
            _ => None,
        }
    }

    /// O ComboBox que disparou o evento (`None` se o `sender` não é um ComboBox deste form).
    pub fn sender_as_combo_box(&self, ui: &Ui, sender: ComponentId) -> Option<ComboBox> {
        self.find_combo_box(ui.name(sender)?)
    }

    /// O FlowLayout deste form com o nome (`None` se não há um FlowLayout com ele).
    pub fn find_flow_layout(&self, name: &str) -> Option<FlowLayout> {
        match name {
            "pnlOpcoes" => Some(self.pnlOpcoes),
            _ => None,
        }
    }

    /// O FlowLayout que disparou o evento (`None` se o `sender` não é um FlowLayout deste form).
    pub fn sender_as_flow_layout(&self, ui: &Ui, sender: ComponentId) -> Option<FlowLayout> {
        self.find_flow_layout(ui.name(sender)?)
    }

    /// O Memo deste form com o nome (`None` se não há um Memo com ele).
    pub fn find_memo(&self, name: &str) -> Option<Memo> {
        match name {
            "memUuids" => Some(self.memUuids),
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
            "nbxQuantidade" => Some(self.nbxQuantidade),
            _ => None,
        }
    }

    /// O NumberBox que disparou o evento (`None` se o `sender` não é um NumberBox deste form).
    pub fn sender_as_number_box(&self, ui: &Ui, sender: ComponentId) -> Option<NumberBox> {
        self.find_number_box(ui.name(sender)?)
    }
}
