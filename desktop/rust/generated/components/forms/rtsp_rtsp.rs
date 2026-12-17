
/// O form frmRtsp: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmRtsp {
    pub form: Form,
    pub lblTitulo: Label,
    pub data: super::rtsp_rtsp::Data,
}

/// Os componentes do frmRtsp sem o estado, para o código fora dos handlers
/// (`FrmRtsp::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmRtspComponents {
    pub form: Form,
    pub lblTitulo: Label,
}

impl std::ops::Deref for FrmRtsp {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmRtsp {
    /// Monta a instância de um frmRtsp recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lblTitulo: Label { id: handles::resolve(ui, root, "lblTitulo", "Label", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmRtsp não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmRtspComponents {
            form: instance.form,
            lblTitulo: instance.lblTitulo,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmRtsp aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmRtsp chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmRtspComponents> {
        ui.form_components(ui.find_path("frmRtsp")?)
    }

    /// Cria o frmRtsp (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmRtsp")
    }

    /// Cria mais um frmRtsp dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmRtsp`, `frmRtsp2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmRtspComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmRtsp")?;
        let name = ui.free_name_in(parent, "frmRtsp");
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

    /// Os componentes de uma instância do frmRtsp (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmRtspComponents> {
        ui.form_components(root)
    }

    /// O frmRtsp aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmRtsp, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmRtsp> {
        ui.form_instance(ui.find_path("frmRtsp")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmRtsp> {
        let form = ui.find_path("frmRtsp")?;
        ui.form_instance_mut(form)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblTitulo" => Some(self.lblTitulo),
            _ => None,
        }
    }

    /// O Label que disparou o evento (`None` se o `sender` não é um Label deste form).
    pub fn sender_as_label(&self, ui: &Ui, sender: ComponentId) -> Option<Label> {
        self.find_label(ui.name(sender)?)
    }
}
