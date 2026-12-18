
/// O form frmCodigos: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmCodigos {
    pub form: Form,
    pub dlgSalvar: SaveDialog,
    pub dlgPasta: OpenDialog,
    pub pnlOpcoes: FlowLayout,
    pub cmbFormato: ComboBox,
    pub cmbCorrecao: ComboBox,
    pub btnSalvar: Button,
    pub btnSalvarLote: Button,
    pub lblDica: Label,
    pub pnlLote: Panel,
    pub memLote: Memo,
    pub lstLinhas: ListBox,
    pub estVazio: EmptyState,
    pub bcdCodigo: Barcode,
    pub data: super::geradores_codigos::Data,
}

/// Os componentes do frmCodigos sem o estado, para o código fora dos handlers
/// (`FrmCodigos::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmCodigosComponents {
    pub form: Form,
    pub dlgSalvar: SaveDialog,
    pub dlgPasta: OpenDialog,
    pub pnlOpcoes: FlowLayout,
    pub cmbFormato: ComboBox,
    pub cmbCorrecao: ComboBox,
    pub btnSalvar: Button,
    pub btnSalvarLote: Button,
    pub lblDica: Label,
    pub pnlLote: Panel,
    pub memLote: Memo,
    pub lstLinhas: ListBox,
    pub estVazio: EmptyState,
    pub bcdCodigo: Barcode,
}

impl std::ops::Deref for FrmCodigos {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmCodigos {
    /// Monta a instância de um frmCodigos recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            dlgSalvar: SaveDialog { id: handles::resolve(ui, root, "dlgSalvar", "SaveDialog", &mut problems) },
            dlgPasta: OpenDialog { id: handles::resolve(ui, root, "dlgPasta", "OpenDialog", &mut problems) },
            pnlOpcoes: FlowLayout { id: handles::resolve(ui, root, "pnlOpcoes", "FlowLayout", &mut problems) },
            cmbFormato: ComboBox { id: handles::resolve(ui, root, "cmbFormato", "ComboBox", &mut problems) },
            cmbCorrecao: ComboBox { id: handles::resolve(ui, root, "cmbCorrecao", "ComboBox", &mut problems) },
            btnSalvar: Button { id: handles::resolve(ui, root, "btnSalvar", "Button", &mut problems) },
            btnSalvarLote: Button { id: handles::resolve(ui, root, "btnSalvarLote", "Button", &mut problems) },
            lblDica: Label { id: handles::resolve(ui, root, "lblDica", "Label", &mut problems) },
            pnlLote: Panel { id: handles::resolve(ui, root, "pnlLote", "Panel", &mut problems) },
            memLote: Memo { id: handles::resolve(ui, root, "memLote", "Memo", &mut problems) },
            lstLinhas: ListBox { id: handles::resolve(ui, root, "lstLinhas", "ListBox", &mut problems) },
            estVazio: EmptyState { id: handles::resolve(ui, root, "estVazio", "EmptyState", &mut problems) },
            bcdCodigo: Barcode { id: handles::resolve(ui, root, "bcdCodigo", "Barcode", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmCodigos não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmCodigosComponents {
            form: instance.form,
            dlgSalvar: instance.dlgSalvar,
            dlgPasta: instance.dlgPasta,
            pnlOpcoes: instance.pnlOpcoes,
            cmbFormato: instance.cmbFormato,
            cmbCorrecao: instance.cmbCorrecao,
            btnSalvar: instance.btnSalvar,
            btnSalvarLote: instance.btnSalvarLote,
            lblDica: instance.lblDica,
            pnlLote: instance.pnlLote,
            memLote: instance.memLote,
            lstLinhas: instance.lstLinhas,
            estVazio: instance.estVazio,
            bcdCodigo: instance.bcdCodigo,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmCodigos aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmCodigos chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmCodigosComponents> {
        ui.form_components(ui.find_path("frmCodigos")?)
    }

    /// Cria o frmCodigos (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmCodigos")
    }

    /// Cria mais um frmCodigos dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmCodigos`, `frmCodigos2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmCodigosComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmCodigos")?;
        let name = ui.free_name_in(parent, "frmCodigos");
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

    /// Os componentes de uma instância do frmCodigos (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmCodigosComponents> {
        ui.form_components(root)
    }

    /// O frmCodigos aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmCodigos, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmCodigos> {
        ui.form_instance(ui.find_path("frmCodigos")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmCodigos> {
        let form = ui.find_path("frmCodigos")?;
        ui.form_instance_mut(form)
    }

    /// O Barcode deste form com o nome (`None` se não há um Barcode com ele).
    pub fn find_barcode(&self, name: &str) -> Option<Barcode> {
        match name {
            "bcdCodigo" => Some(self.bcdCodigo),
            _ => None,
        }
    }

    /// O Barcode que disparou o evento (`None` se o `sender` não é um Barcode deste form).
    pub fn sender_as_barcode(&self, ui: &Ui, sender: ComponentId) -> Option<Barcode> {
        self.find_barcode(ui.name(sender)?)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnSalvar" => Some(self.btnSalvar),
            "btnSalvarLote" => Some(self.btnSalvarLote),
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
            "cmbFormato" => Some(self.cmbFormato),
            "cmbCorrecao" => Some(self.cmbCorrecao),
            _ => None,
        }
    }

    /// O ComboBox que disparou o evento (`None` se o `sender` não é um ComboBox deste form).
    pub fn sender_as_combo_box(&self, ui: &Ui, sender: ComponentId) -> Option<ComboBox> {
        self.find_combo_box(ui.name(sender)?)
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
            "pnlOpcoes" => Some(self.pnlOpcoes),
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
            "lblDica" => Some(self.lblDica),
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
            "lstLinhas" => Some(self.lstLinhas),
            _ => None,
        }
    }

    /// O ListBox que disparou o evento (`None` se o `sender` não é um ListBox deste form).
    pub fn sender_as_list_box(&self, ui: &Ui, sender: ComponentId) -> Option<ListBox> {
        self.find_list_box(ui.name(sender)?)
    }

    /// O Memo deste form com o nome (`None` se não há um Memo com ele).
    pub fn find_memo(&self, name: &str) -> Option<Memo> {
        match name {
            "memLote" => Some(self.memLote),
            _ => None,
        }
    }

    /// O Memo que disparou o evento (`None` se o `sender` não é um Memo deste form).
    pub fn sender_as_memo(&self, ui: &Ui, sender: ComponentId) -> Option<Memo> {
        self.find_memo(ui.name(sender)?)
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
            "pnlLote" => Some(self.pnlLote),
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
            "dlgSalvar" => Some(self.dlgSalvar),
            _ => None,
        }
    }

    /// O SaveDialog que disparou o evento (`None` se o `sender` não é um SaveDialog deste form).
    pub fn sender_as_save_dialog(&self, ui: &Ui, sender: ComponentId) -> Option<SaveDialog> {
        self.find_save_dialog(ui.name(sender)?)
    }
}
