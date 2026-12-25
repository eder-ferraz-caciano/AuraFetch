
/// O form frmDiagram: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmDiagram {
    pub form: Form,
    pub tmrProgresso: Timer,
    pub dlgPasta: OpenDialog,
    pub dlgExportar: SaveDialog,
    pub pnlTopo: FlowLayout,
    pub btnEscolher: Button,
    pub btnVoltar: Button,
    pub btnAvancar: Button,
    pub btnVisaoGeral: Button,
    pub edtFiltro: Edit,
    pub btnPng: Button,
    pub btnSvg: Button,
    pub lblPasta: Label,
    pub pnlCaminho: Panel,
    pub edtCaminho: Edit,
    pub btnAbrirCaminho: Button,
    pub btnCancelar: Button,
    pub pnlDetalhes: Panel,
    pub lblDetalhes: Label,
    pub memDetalhes: Memo,
    pub estVazio: EmptyState,
    pub pnlGrafos: Panel,
    pub pnlTrilha: FlowLayout,
    pub grfDiagrama: NodeGraph,
    pub estFiltroVazio: EmptyState,
    pub data: super::diagram_diagram::Data,
}

/// Os componentes do frmDiagram sem o estado, para o código fora dos handlers
/// (`FrmDiagram::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmDiagramComponents {
    pub form: Form,
    pub tmrProgresso: Timer,
    pub dlgPasta: OpenDialog,
    pub dlgExportar: SaveDialog,
    pub pnlTopo: FlowLayout,
    pub btnEscolher: Button,
    pub btnVoltar: Button,
    pub btnAvancar: Button,
    pub btnVisaoGeral: Button,
    pub edtFiltro: Edit,
    pub btnPng: Button,
    pub btnSvg: Button,
    pub lblPasta: Label,
    pub pnlCaminho: Panel,
    pub edtCaminho: Edit,
    pub btnAbrirCaminho: Button,
    pub btnCancelar: Button,
    pub pnlDetalhes: Panel,
    pub lblDetalhes: Label,
    pub memDetalhes: Memo,
    pub estVazio: EmptyState,
    pub pnlGrafos: Panel,
    pub pnlTrilha: FlowLayout,
    pub grfDiagrama: NodeGraph,
    pub estFiltroVazio: EmptyState,
}

impl std::ops::Deref for FrmDiagram {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmDiagram {
    /// Monta a instância de um frmDiagram recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            tmrProgresso: Timer { id: handles::resolve(ui, root, "tmrProgresso", "Timer", &mut problems) },
            dlgPasta: OpenDialog { id: handles::resolve(ui, root, "dlgPasta", "OpenDialog", &mut problems) },
            dlgExportar: SaveDialog { id: handles::resolve(ui, root, "dlgExportar", "SaveDialog", &mut problems) },
            pnlTopo: FlowLayout { id: handles::resolve(ui, root, "pnlTopo", "FlowLayout", &mut problems) },
            btnEscolher: Button { id: handles::resolve(ui, root, "btnEscolher", "Button", &mut problems) },
            btnVoltar: Button { id: handles::resolve(ui, root, "btnVoltar", "Button", &mut problems) },
            btnAvancar: Button { id: handles::resolve(ui, root, "btnAvancar", "Button", &mut problems) },
            btnVisaoGeral: Button { id: handles::resolve(ui, root, "btnVisaoGeral", "Button", &mut problems) },
            edtFiltro: Edit { id: handles::resolve(ui, root, "edtFiltro", "Edit", &mut problems) },
            btnPng: Button { id: handles::resolve(ui, root, "btnPng", "Button", &mut problems) },
            btnSvg: Button { id: handles::resolve(ui, root, "btnSvg", "Button", &mut problems) },
            lblPasta: Label { id: handles::resolve(ui, root, "lblPasta", "Label", &mut problems) },
            pnlCaminho: Panel { id: handles::resolve(ui, root, "pnlCaminho", "Panel", &mut problems) },
            edtCaminho: Edit { id: handles::resolve(ui, root, "edtCaminho", "Edit", &mut problems) },
            btnAbrirCaminho: Button { id: handles::resolve(ui, root, "btnAbrirCaminho", "Button", &mut problems) },
            btnCancelar: Button { id: handles::resolve(ui, root, "btnCancelar", "Button", &mut problems) },
            pnlDetalhes: Panel { id: handles::resolve(ui, root, "pnlDetalhes", "Panel", &mut problems) },
            lblDetalhes: Label { id: handles::resolve(ui, root, "lblDetalhes", "Label", &mut problems) },
            memDetalhes: Memo { id: handles::resolve(ui, root, "memDetalhes", "Memo", &mut problems) },
            estVazio: EmptyState { id: handles::resolve(ui, root, "estVazio", "EmptyState", &mut problems) },
            pnlGrafos: Panel { id: handles::resolve(ui, root, "pnlGrafos", "Panel", &mut problems) },
            pnlTrilha: FlowLayout { id: handles::resolve(ui, root, "pnlTrilha", "FlowLayout", &mut problems) },
            grfDiagrama: NodeGraph { id: handles::resolve(ui, root, "grfDiagrama", "NodeGraph", &mut problems) },
            estFiltroVazio: EmptyState { id: handles::resolve(ui, root, "estFiltroVazio", "EmptyState", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmDiagram não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmDiagramComponents {
            form: instance.form,
            tmrProgresso: instance.tmrProgresso,
            dlgPasta: instance.dlgPasta,
            dlgExportar: instance.dlgExportar,
            pnlTopo: instance.pnlTopo,
            btnEscolher: instance.btnEscolher,
            btnVoltar: instance.btnVoltar,
            btnAvancar: instance.btnAvancar,
            btnVisaoGeral: instance.btnVisaoGeral,
            edtFiltro: instance.edtFiltro,
            btnPng: instance.btnPng,
            btnSvg: instance.btnSvg,
            lblPasta: instance.lblPasta,
            pnlCaminho: instance.pnlCaminho,
            edtCaminho: instance.edtCaminho,
            btnAbrirCaminho: instance.btnAbrirCaminho,
            btnCancelar: instance.btnCancelar,
            pnlDetalhes: instance.pnlDetalhes,
            lblDetalhes: instance.lblDetalhes,
            memDetalhes: instance.memDetalhes,
            estVazio: instance.estVazio,
            pnlGrafos: instance.pnlGrafos,
            pnlTrilha: instance.pnlTrilha,
            grfDiagrama: instance.grfDiagrama,
            estFiltroVazio: instance.estFiltroVazio,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmDiagram aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmDiagram chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmDiagramComponents> {
        ui.form_components(ui.find_path("frmDiagram")?)
    }

    /// Cria o frmDiagram (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmDiagram")
    }

    /// Cria mais um frmDiagram dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmDiagram`, `frmDiagram2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmDiagramComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmDiagram")?;
        let name = ui.free_name_in(parent, "frmDiagram");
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

    /// Os componentes de uma instância do frmDiagram (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmDiagramComponents> {
        ui.form_components(root)
    }

    /// O frmDiagram aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmDiagram, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmDiagram> {
        ui.form_instance(ui.find_path("frmDiagram")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmDiagram> {
        let form = ui.find_path("frmDiagram")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnEscolher" => Some(self.btnEscolher),
            "btnVoltar" => Some(self.btnVoltar),
            "btnAvancar" => Some(self.btnAvancar),
            "btnVisaoGeral" => Some(self.btnVisaoGeral),
            "btnPng" => Some(self.btnPng),
            "btnSvg" => Some(self.btnSvg),
            "btnAbrirCaminho" => Some(self.btnAbrirCaminho),
            "btnCancelar" => Some(self.btnCancelar),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O Edit deste form com o nome (`None` se não há um Edit com ele).
    pub fn find_edit(&self, name: &str) -> Option<Edit> {
        match name {
            "edtFiltro" => Some(self.edtFiltro),
            "edtCaminho" => Some(self.edtCaminho),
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
            "estFiltroVazio" => Some(self.estFiltroVazio),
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
            "pnlTopo" => Some(self.pnlTopo),
            "pnlTrilha" => Some(self.pnlTrilha),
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
            "lblPasta" => Some(self.lblPasta),
            "lblDetalhes" => Some(self.lblDetalhes),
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
            "memDetalhes" => Some(self.memDetalhes),
            _ => None,
        }
    }

    /// O Memo que disparou o evento (`None` se o `sender` não é um Memo deste form).
    pub fn sender_as_memo(&self, ui: &Ui, sender: ComponentId) -> Option<Memo> {
        self.find_memo(ui.name(sender)?)
    }

    /// O NodeGraph deste form com o nome (`None` se não há um NodeGraph com ele).
    pub fn find_node_graph(&self, name: &str) -> Option<NodeGraph> {
        match name {
            "grfDiagrama" => Some(self.grfDiagrama),
            _ => None,
        }
    }

    /// O NodeGraph que disparou o evento (`None` se o `sender` não é um NodeGraph deste form).
    pub fn sender_as_node_graph(&self, ui: &Ui, sender: ComponentId) -> Option<NodeGraph> {
        self.find_node_graph(ui.name(sender)?)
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
            "pnlCaminho" => Some(self.pnlCaminho),
            "pnlDetalhes" => Some(self.pnlDetalhes),
            "pnlGrafos" => Some(self.pnlGrafos),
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
            "dlgExportar" => Some(self.dlgExportar),
            _ => None,
        }
    }

    /// O SaveDialog que disparou o evento (`None` se o `sender` não é um SaveDialog deste form).
    pub fn sender_as_save_dialog(&self, ui: &Ui, sender: ComponentId) -> Option<SaveDialog> {
        self.find_save_dialog(ui.name(sender)?)
    }

    /// O Timer deste form com o nome (`None` se não há um Timer com ele).
    pub fn find_timer(&self, name: &str) -> Option<Timer> {
        match name {
            "tmrProgresso" => Some(self.tmrProgresso),
            _ => None,
        }
    }

    /// O Timer que disparou o evento (`None` se o `sender` não é um Timer deste form).
    pub fn sender_as_timer(&self, ui: &Ui, sender: ComponentId) -> Option<Timer> {
        self.find_timer(ui.name(sender)?)
    }
}
