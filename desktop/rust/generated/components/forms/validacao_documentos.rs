
/// O form frmDocumentos: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmDocumentos {
    pub form: Form,
    pub clpArea: Clipboard,
    pub pnlOpcoes: Panel,
    pub btnGerarCpf: Button,
    pub btnGerarCnpj: Button,
    pub btnCopiar: Button,
    pub lblResumo: Label,
    pub memDocumentos: Memo,
    pub memResultado: Memo,
    pub data: super::validacao_documentos::Data,
}

/// Os componentes do frmDocumentos sem o estado, para o código fora dos handlers
/// (`FrmDocumentos::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmDocumentosComponents {
    pub form: Form,
    pub clpArea: Clipboard,
    pub pnlOpcoes: Panel,
    pub btnGerarCpf: Button,
    pub btnGerarCnpj: Button,
    pub btnCopiar: Button,
    pub lblResumo: Label,
    pub memDocumentos: Memo,
    pub memResultado: Memo,
}

impl std::ops::Deref for FrmDocumentos {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmDocumentos {
    /// Monta a instância de um frmDocumentos recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            clpArea: Clipboard { id: handles::resolve(ui, root, "clpArea", "Clipboard", &mut problems) },
            pnlOpcoes: Panel { id: handles::resolve(ui, root, "pnlOpcoes", "Panel", &mut problems) },
            btnGerarCpf: Button { id: handles::resolve(ui, root, "btnGerarCpf", "Button", &mut problems) },
            btnGerarCnpj: Button { id: handles::resolve(ui, root, "btnGerarCnpj", "Button", &mut problems) },
            btnCopiar: Button { id: handles::resolve(ui, root, "btnCopiar", "Button", &mut problems) },
            lblResumo: Label { id: handles::resolve(ui, root, "lblResumo", "Label", &mut problems) },
            memDocumentos: Memo { id: handles::resolve(ui, root, "memDocumentos", "Memo", &mut problems) },
            memResultado: Memo { id: handles::resolve(ui, root, "memResultado", "Memo", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmDocumentos não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmDocumentosComponents {
            form: instance.form,
            clpArea: instance.clpArea,
            pnlOpcoes: instance.pnlOpcoes,
            btnGerarCpf: instance.btnGerarCpf,
            btnGerarCnpj: instance.btnGerarCnpj,
            btnCopiar: instance.btnCopiar,
            lblResumo: instance.lblResumo,
            memDocumentos: instance.memDocumentos,
            memResultado: instance.memResultado,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmDocumentos aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmDocumentos chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmDocumentosComponents> {
        ui.form_components(ui.find_path("frmDocumentos")?)
    }

    /// Cria o frmDocumentos (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmDocumentos")
    }

    /// Cria mais um frmDocumentos dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmDocumentos`, `frmDocumentos2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmDocumentosComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmDocumentos")?;
        let name = ui.free_name_in(parent, "frmDocumentos");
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

    /// Os componentes de uma instância do frmDocumentos (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmDocumentosComponents> {
        ui.form_components(root)
    }

    /// O frmDocumentos aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmDocumentos, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmDocumentos> {
        ui.form_instance(ui.find_path("frmDocumentos")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmDocumentos> {
        let form = ui.find_path("frmDocumentos")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnGerarCpf" => Some(self.btnGerarCpf),
            "btnGerarCnpj" => Some(self.btnGerarCnpj),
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
            "memDocumentos" => Some(self.memDocumentos),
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
            "pnlOpcoes" => Some(self.pnlOpcoes),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }
}
