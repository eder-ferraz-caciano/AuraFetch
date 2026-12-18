
/// O form frmHash: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmHash {
    pub form: Form,
    pub dlgArquivo: OpenDialog,
    pub clpArea: Clipboard,
    pub pnlOpcoes: Panel,
    pub edtSalt: Edit,
    pub btnArquivo: Button,
    pub btnCopiar: Button,
    pub lblOrigem: Label,
    pub memHashes: Memo,
    pub memTexto: Memo,
    pub data: super::texto_hash::Data,
}

/// Os componentes do frmHash sem o estado, para o código fora dos handlers
/// (`FrmHash::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmHashComponents {
    pub form: Form,
    pub dlgArquivo: OpenDialog,
    pub clpArea: Clipboard,
    pub pnlOpcoes: Panel,
    pub edtSalt: Edit,
    pub btnArquivo: Button,
    pub btnCopiar: Button,
    pub lblOrigem: Label,
    pub memHashes: Memo,
    pub memTexto: Memo,
}

impl std::ops::Deref for FrmHash {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmHash {
    /// Monta a instância de um frmHash recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            dlgArquivo: OpenDialog { id: handles::resolve(ui, root, "dlgArquivo", "OpenDialog", &mut problems) },
            clpArea: Clipboard { id: handles::resolve(ui, root, "clpArea", "Clipboard", &mut problems) },
            pnlOpcoes: Panel { id: handles::resolve(ui, root, "pnlOpcoes", "Panel", &mut problems) },
            edtSalt: Edit { id: handles::resolve(ui, root, "edtSalt", "Edit", &mut problems) },
            btnArquivo: Button { id: handles::resolve(ui, root, "btnArquivo", "Button", &mut problems) },
            btnCopiar: Button { id: handles::resolve(ui, root, "btnCopiar", "Button", &mut problems) },
            lblOrigem: Label { id: handles::resolve(ui, root, "lblOrigem", "Label", &mut problems) },
            memHashes: Memo { id: handles::resolve(ui, root, "memHashes", "Memo", &mut problems) },
            memTexto: Memo { id: handles::resolve(ui, root, "memTexto", "Memo", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmHash não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmHashComponents {
            form: instance.form,
            dlgArquivo: instance.dlgArquivo,
            clpArea: instance.clpArea,
            pnlOpcoes: instance.pnlOpcoes,
            edtSalt: instance.edtSalt,
            btnArquivo: instance.btnArquivo,
            btnCopiar: instance.btnCopiar,
            lblOrigem: instance.lblOrigem,
            memHashes: instance.memHashes,
            memTexto: instance.memTexto,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmHash aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmHash chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmHashComponents> {
        ui.form_components(ui.find_path("frmHash")?)
    }

    /// Cria o frmHash (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmHash")
    }

    /// Cria mais um frmHash dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmHash`, `frmHash2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmHashComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmHash")?;
        let name = ui.free_name_in(parent, "frmHash");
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

    /// Os componentes de uma instância do frmHash (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmHashComponents> {
        ui.form_components(root)
    }

    /// O frmHash aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmHash, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmHash> {
        ui.form_instance(ui.find_path("frmHash")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmHash> {
        let form = ui.find_path("frmHash")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnArquivo" => Some(self.btnArquivo),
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

    /// O Edit deste form com o nome (`None` se não há um Edit com ele).
    pub fn find_edit(&self, name: &str) -> Option<Edit> {
        match name {
            "edtSalt" => Some(self.edtSalt),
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
            "lblOrigem" => Some(self.lblOrigem),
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
            "memHashes" => Some(self.memHashes),
            "memTexto" => Some(self.memTexto),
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
            "dlgArquivo" => Some(self.dlgArquivo),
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
            "pnlOpcoes" => Some(self.pnlOpcoes),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }
}
