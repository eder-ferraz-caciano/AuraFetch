
/// O form frmRede: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmRede {
    pub form: Form,
    pub pnlHost: Panel,
    pub edtHost: Edit,
    pub btnPing: Button,
    pub pnlPorta: Panel,
    pub lblPorta: Label,
    pub edtPorta: Edit,
    pub btnPorta: Button,
    pub pnlDns: FlowLayout,
    pub lblDns: Label,
    pub cmbTipoDns: ComboBox,
    pub btnDns: Button,
    pub btnMeuIp: Button,
    pub estVazio: EmptyState,
    pub memResultado: Memo,
    pub data: super::rede_rede::Data,
}

/// Os componentes do frmRede sem o estado, para o código fora dos handlers
/// (`FrmRede::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmRedeComponents {
    pub form: Form,
    pub pnlHost: Panel,
    pub edtHost: Edit,
    pub btnPing: Button,
    pub pnlPorta: Panel,
    pub lblPorta: Label,
    pub edtPorta: Edit,
    pub btnPorta: Button,
    pub pnlDns: FlowLayout,
    pub lblDns: Label,
    pub cmbTipoDns: ComboBox,
    pub btnDns: Button,
    pub btnMeuIp: Button,
    pub estVazio: EmptyState,
    pub memResultado: Memo,
}

impl std::ops::Deref for FrmRede {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmRede {
    /// Monta a instância de um frmRede recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            pnlHost: Panel { id: handles::resolve(ui, root, "pnlHost", "Panel", &mut problems) },
            edtHost: Edit { id: handles::resolve(ui, root, "edtHost", "Edit", &mut problems) },
            btnPing: Button { id: handles::resolve(ui, root, "btnPing", "Button", &mut problems) },
            pnlPorta: Panel { id: handles::resolve(ui, root, "pnlPorta", "Panel", &mut problems) },
            lblPorta: Label { id: handles::resolve(ui, root, "lblPorta", "Label", &mut problems) },
            edtPorta: Edit { id: handles::resolve(ui, root, "edtPorta", "Edit", &mut problems) },
            btnPorta: Button { id: handles::resolve(ui, root, "btnPorta", "Button", &mut problems) },
            pnlDns: FlowLayout { id: handles::resolve(ui, root, "pnlDns", "FlowLayout", &mut problems) },
            lblDns: Label { id: handles::resolve(ui, root, "lblDns", "Label", &mut problems) },
            cmbTipoDns: ComboBox { id: handles::resolve(ui, root, "cmbTipoDns", "ComboBox", &mut problems) },
            btnDns: Button { id: handles::resolve(ui, root, "btnDns", "Button", &mut problems) },
            btnMeuIp: Button { id: handles::resolve(ui, root, "btnMeuIp", "Button", &mut problems) },
            estVazio: EmptyState { id: handles::resolve(ui, root, "estVazio", "EmptyState", &mut problems) },
            memResultado: Memo { id: handles::resolve(ui, root, "memResultado", "Memo", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmRede não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmRedeComponents {
            form: instance.form,
            pnlHost: instance.pnlHost,
            edtHost: instance.edtHost,
            btnPing: instance.btnPing,
            pnlPorta: instance.pnlPorta,
            lblPorta: instance.lblPorta,
            edtPorta: instance.edtPorta,
            btnPorta: instance.btnPorta,
            pnlDns: instance.pnlDns,
            lblDns: instance.lblDns,
            cmbTipoDns: instance.cmbTipoDns,
            btnDns: instance.btnDns,
            btnMeuIp: instance.btnMeuIp,
            estVazio: instance.estVazio,
            memResultado: instance.memResultado,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmRede aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmRede chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmRedeComponents> {
        ui.form_components(ui.find_path("frmRede")?)
    }

    /// Cria o frmRede (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmRede")
    }

    /// Cria mais um frmRede dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmRede`, `frmRede2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmRedeComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmRede")?;
        let name = ui.free_name_in(parent, "frmRede");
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

    /// Os componentes de uma instância do frmRede (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmRedeComponents> {
        ui.form_components(root)
    }

    /// O frmRede aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmRede, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmRede> {
        ui.form_instance(ui.find_path("frmRede")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmRede> {
        let form = ui.find_path("frmRede")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnPing" => Some(self.btnPing),
            "btnPorta" => Some(self.btnPorta),
            "btnDns" => Some(self.btnDns),
            "btnMeuIp" => Some(self.btnMeuIp),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O ComboBox deste form com o nome (`None` se não há um ComboBox com ele).
    pub fn find_combo_box(&self, name: &str) -> Option<ComboBox> {
        match name {
            "cmbTipoDns" => Some(self.cmbTipoDns),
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
            "edtHost" => Some(self.edtHost),
            "edtPorta" => Some(self.edtPorta),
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
            "pnlDns" => Some(self.pnlDns),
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
            "lblPorta" => Some(self.lblPorta),
            "lblDns" => Some(self.lblDns),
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
            "memResultado" => Some(self.memResultado),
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
            "pnlHost" => Some(self.pnlHost),
            "pnlPorta" => Some(self.pnlPorta),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }
}
