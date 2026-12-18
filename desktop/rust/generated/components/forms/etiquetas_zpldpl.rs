
/// O form frmZplDpl: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmZplDpl {
    pub form: Form,
    pub pnlOpcoes: FlowLayout,
    pub cmbLinguagem: ComboBox,
    pub cmbTamanho: ComboBox,
    pub btnModelo: Button,
    pub edtImpressora: Edit,
    pub nbxPorta: NumberBox,
    pub btnImprimir: Button,
    pub lblSituacao: Label,
    pub pnlCodigo: Panel,
    pub memCodigo: CodeEditor,
    pub memReferencia: Memo,
    pub pnlElementos: Panel,
    pub lstElementos: ListBox,
    pub pnlEdicao: Panel,
    pub edtDado: Edit,
    pub pnlMover: Panel,
    pub btnEsquerda: Button,
    pub btnCima: Button,
    pub btnBaixo: Button,
    pub btnDireita: Button,
    pub nbxPasso: NumberBox,
    pub pnlPrevia: Panel,
    pub pnlBotoesPrevia: Panel,
    pub lblPrevia: Label,
    pub btnLabelary: Button,
    pub svgPrevia: Svg,
    pub imgLabelary: Image,
    pub data: super::etiquetas_zpldpl::Data,
}

/// Os componentes do frmZplDpl sem o estado, para o código fora dos handlers
/// (`FrmZplDpl::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmZplDplComponents {
    pub form: Form,
    pub pnlOpcoes: FlowLayout,
    pub cmbLinguagem: ComboBox,
    pub cmbTamanho: ComboBox,
    pub btnModelo: Button,
    pub edtImpressora: Edit,
    pub nbxPorta: NumberBox,
    pub btnImprimir: Button,
    pub lblSituacao: Label,
    pub pnlCodigo: Panel,
    pub memCodigo: CodeEditor,
    pub memReferencia: Memo,
    pub pnlElementos: Panel,
    pub lstElementos: ListBox,
    pub pnlEdicao: Panel,
    pub edtDado: Edit,
    pub pnlMover: Panel,
    pub btnEsquerda: Button,
    pub btnCima: Button,
    pub btnBaixo: Button,
    pub btnDireita: Button,
    pub nbxPasso: NumberBox,
    pub pnlPrevia: Panel,
    pub pnlBotoesPrevia: Panel,
    pub lblPrevia: Label,
    pub btnLabelary: Button,
    pub svgPrevia: Svg,
    pub imgLabelary: Image,
}

impl std::ops::Deref for FrmZplDpl {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmZplDpl {
    /// Monta a instância de um frmZplDpl recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            pnlOpcoes: FlowLayout { id: handles::resolve(ui, root, "pnlOpcoes", "FlowLayout", &mut problems) },
            cmbLinguagem: ComboBox { id: handles::resolve(ui, root, "cmbLinguagem", "ComboBox", &mut problems) },
            cmbTamanho: ComboBox { id: handles::resolve(ui, root, "cmbTamanho", "ComboBox", &mut problems) },
            btnModelo: Button { id: handles::resolve(ui, root, "btnModelo", "Button", &mut problems) },
            edtImpressora: Edit { id: handles::resolve(ui, root, "edtImpressora", "Edit", &mut problems) },
            nbxPorta: NumberBox { id: handles::resolve(ui, root, "nbxPorta", "NumberBox", &mut problems) },
            btnImprimir: Button { id: handles::resolve(ui, root, "btnImprimir", "Button", &mut problems) },
            lblSituacao: Label { id: handles::resolve(ui, root, "lblSituacao", "Label", &mut problems) },
            pnlCodigo: Panel { id: handles::resolve(ui, root, "pnlCodigo", "Panel", &mut problems) },
            memCodigo: CodeEditor { id: handles::resolve(ui, root, "memCodigo", "CodeEditor", &mut problems) },
            memReferencia: Memo { id: handles::resolve(ui, root, "memReferencia", "Memo", &mut problems) },
            pnlElementos: Panel { id: handles::resolve(ui, root, "pnlElementos", "Panel", &mut problems) },
            lstElementos: ListBox { id: handles::resolve(ui, root, "lstElementos", "ListBox", &mut problems) },
            pnlEdicao: Panel { id: handles::resolve(ui, root, "pnlEdicao", "Panel", &mut problems) },
            edtDado: Edit { id: handles::resolve(ui, root, "edtDado", "Edit", &mut problems) },
            pnlMover: Panel { id: handles::resolve(ui, root, "pnlMover", "Panel", &mut problems) },
            btnEsquerda: Button { id: handles::resolve(ui, root, "btnEsquerda", "Button", &mut problems) },
            btnCima: Button { id: handles::resolve(ui, root, "btnCima", "Button", &mut problems) },
            btnBaixo: Button { id: handles::resolve(ui, root, "btnBaixo", "Button", &mut problems) },
            btnDireita: Button { id: handles::resolve(ui, root, "btnDireita", "Button", &mut problems) },
            nbxPasso: NumberBox { id: handles::resolve(ui, root, "nbxPasso", "NumberBox", &mut problems) },
            pnlPrevia: Panel { id: handles::resolve(ui, root, "pnlPrevia", "Panel", &mut problems) },
            pnlBotoesPrevia: Panel { id: handles::resolve(ui, root, "pnlBotoesPrevia", "Panel", &mut problems) },
            lblPrevia: Label { id: handles::resolve(ui, root, "lblPrevia", "Label", &mut problems) },
            btnLabelary: Button { id: handles::resolve(ui, root, "btnLabelary", "Button", &mut problems) },
            svgPrevia: Svg { id: handles::resolve(ui, root, "svgPrevia", "Svg", &mut problems) },
            imgLabelary: Image { id: handles::resolve(ui, root, "imgLabelary", "Image", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmZplDpl não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmZplDplComponents {
            form: instance.form,
            pnlOpcoes: instance.pnlOpcoes,
            cmbLinguagem: instance.cmbLinguagem,
            cmbTamanho: instance.cmbTamanho,
            btnModelo: instance.btnModelo,
            edtImpressora: instance.edtImpressora,
            nbxPorta: instance.nbxPorta,
            btnImprimir: instance.btnImprimir,
            lblSituacao: instance.lblSituacao,
            pnlCodigo: instance.pnlCodigo,
            memCodigo: instance.memCodigo,
            memReferencia: instance.memReferencia,
            pnlElementos: instance.pnlElementos,
            lstElementos: instance.lstElementos,
            pnlEdicao: instance.pnlEdicao,
            edtDado: instance.edtDado,
            pnlMover: instance.pnlMover,
            btnEsquerda: instance.btnEsquerda,
            btnCima: instance.btnCima,
            btnBaixo: instance.btnBaixo,
            btnDireita: instance.btnDireita,
            nbxPasso: instance.nbxPasso,
            pnlPrevia: instance.pnlPrevia,
            pnlBotoesPrevia: instance.pnlBotoesPrevia,
            lblPrevia: instance.lblPrevia,
            btnLabelary: instance.btnLabelary,
            svgPrevia: instance.svgPrevia,
            imgLabelary: instance.imgLabelary,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmZplDpl aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmZplDpl chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmZplDplComponents> {
        ui.form_components(ui.find_path("frmZplDpl")?)
    }

    /// Cria o frmZplDpl (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmZplDpl")
    }

    /// Cria mais um frmZplDpl dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmZplDpl`, `frmZplDpl2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmZplDplComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmZplDpl")?;
        let name = ui.free_name_in(parent, "frmZplDpl");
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

    /// Os componentes de uma instância do frmZplDpl (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmZplDplComponents> {
        ui.form_components(root)
    }

    /// O frmZplDpl aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmZplDpl, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmZplDpl> {
        ui.form_instance(ui.find_path("frmZplDpl")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmZplDpl> {
        let form = ui.find_path("frmZplDpl")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnModelo" => Some(self.btnModelo),
            "btnImprimir" => Some(self.btnImprimir),
            "btnEsquerda" => Some(self.btnEsquerda),
            "btnCima" => Some(self.btnCima),
            "btnBaixo" => Some(self.btnBaixo),
            "btnDireita" => Some(self.btnDireita),
            "btnLabelary" => Some(self.btnLabelary),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O CodeEditor deste form com o nome (`None` se não há um CodeEditor com ele).
    pub fn find_code_editor(&self, name: &str) -> Option<CodeEditor> {
        match name {
            "memCodigo" => Some(self.memCodigo),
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
            "cmbLinguagem" => Some(self.cmbLinguagem),
            "cmbTamanho" => Some(self.cmbTamanho),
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
            "edtImpressora" => Some(self.edtImpressora),
            "edtDado" => Some(self.edtDado),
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
            "pnlOpcoes" => Some(self.pnlOpcoes),
            _ => None,
        }
    }

    /// O FlowLayout que disparou o evento (`None` se o `sender` não é um FlowLayout deste form).
    pub fn sender_as_flow_layout(&self, ui: &Ui, sender: ComponentId) -> Option<FlowLayout> {
        self.find_flow_layout(ui.name(sender)?)
    }

    /// O Image deste form com o nome (`None` se não há um Image com ele).
    pub fn find_image(&self, name: &str) -> Option<Image> {
        match name {
            "imgLabelary" => Some(self.imgLabelary),
            _ => None,
        }
    }

    /// O Image que disparou o evento (`None` se o `sender` não é um Image deste form).
    pub fn sender_as_image(&self, ui: &Ui, sender: ComponentId) -> Option<Image> {
        self.find_image(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblSituacao" => Some(self.lblSituacao),
            "lblPrevia" => Some(self.lblPrevia),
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
            "lstElementos" => Some(self.lstElementos),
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
            "memReferencia" => Some(self.memReferencia),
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
            "nbxPorta" => Some(self.nbxPorta),
            "nbxPasso" => Some(self.nbxPasso),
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
            "pnlCodigo" => Some(self.pnlCodigo),
            "pnlElementos" => Some(self.pnlElementos),
            "pnlEdicao" => Some(self.pnlEdicao),
            "pnlMover" => Some(self.pnlMover),
            "pnlPrevia" => Some(self.pnlPrevia),
            "pnlBotoesPrevia" => Some(self.pnlBotoesPrevia),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }

    /// O Svg deste form com o nome (`None` se não há um Svg com ele).
    pub fn find_svg(&self, name: &str) -> Option<Svg> {
        match name {
            "svgPrevia" => Some(self.svgPrevia),
            _ => None,
        }
    }

    /// O Svg que disparou o evento (`None` se o `sender` não é um Svg deste form).
    pub fn sender_as_svg(&self, ui: &Ui, sender: ComponentId) -> Option<Svg> {
        self.find_svg(ui.name(sender)?)
    }
}
