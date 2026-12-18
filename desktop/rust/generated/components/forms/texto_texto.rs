
/// O form frmTexto: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmTexto {
    pub form: Form,
    pub tabFerramentas: TabControl,
    pub tabCodificar: TabItem,
    pub frmCodificarQuadro: Frame,
    pub tabHash: TabItem,
    pub frmHashQuadro: Frame,
    pub tabJsonYaml: TabItem,
    pub frmJsonYamlQuadro: Frame,
    pub tabDiff: TabItem,
    pub frmDiffQuadro: Frame,
    pub tabRegex: TabItem,
    pub frmRegexQuadro: Frame,
    pub data: super::texto_texto::Data,
}

/// Os componentes do frmTexto sem o estado, para o código fora dos handlers
/// (`FrmTexto::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmTextoComponents {
    pub form: Form,
    pub tabFerramentas: TabControl,
    pub tabCodificar: TabItem,
    pub frmCodificarQuadro: Frame,
    pub tabHash: TabItem,
    pub frmHashQuadro: Frame,
    pub tabJsonYaml: TabItem,
    pub frmJsonYamlQuadro: Frame,
    pub tabDiff: TabItem,
    pub frmDiffQuadro: Frame,
    pub tabRegex: TabItem,
    pub frmRegexQuadro: Frame,
}

impl std::ops::Deref for FrmTexto {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmTexto {
    /// Monta a instância de um frmTexto recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            tabFerramentas: TabControl { id: handles::resolve(ui, root, "tabFerramentas", "TabControl", &mut problems) },
            tabCodificar: TabItem { id: handles::resolve(ui, root, "tabCodificar", "TabItem", &mut problems) },
            frmCodificarQuadro: Frame { id: handles::resolve(ui, root, "frmCodificarQuadro", "Frame", &mut problems) },
            tabHash: TabItem { id: handles::resolve(ui, root, "tabHash", "TabItem", &mut problems) },
            frmHashQuadro: Frame { id: handles::resolve(ui, root, "frmHashQuadro", "Frame", &mut problems) },
            tabJsonYaml: TabItem { id: handles::resolve(ui, root, "tabJsonYaml", "TabItem", &mut problems) },
            frmJsonYamlQuadro: Frame { id: handles::resolve(ui, root, "frmJsonYamlQuadro", "Frame", &mut problems) },
            tabDiff: TabItem { id: handles::resolve(ui, root, "tabDiff", "TabItem", &mut problems) },
            frmDiffQuadro: Frame { id: handles::resolve(ui, root, "frmDiffQuadro", "Frame", &mut problems) },
            tabRegex: TabItem { id: handles::resolve(ui, root, "tabRegex", "TabItem", &mut problems) },
            frmRegexQuadro: Frame { id: handles::resolve(ui, root, "frmRegexQuadro", "Frame", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmTexto não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmTextoComponents {
            form: instance.form,
            tabFerramentas: instance.tabFerramentas,
            tabCodificar: instance.tabCodificar,
            frmCodificarQuadro: instance.frmCodificarQuadro,
            tabHash: instance.tabHash,
            frmHashQuadro: instance.frmHashQuadro,
            tabJsonYaml: instance.tabJsonYaml,
            frmJsonYamlQuadro: instance.frmJsonYamlQuadro,
            tabDiff: instance.tabDiff,
            frmDiffQuadro: instance.frmDiffQuadro,
            tabRegex: instance.tabRegex,
            frmRegexQuadro: instance.frmRegexQuadro,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmTexto aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmTexto chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmTextoComponents> {
        ui.form_components(ui.find_path("frmTexto")?)
    }

    /// Cria o frmTexto (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmTexto")
    }

    /// Cria mais um frmTexto dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmTexto`, `frmTexto2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmTextoComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmTexto")?;
        let name = ui.free_name_in(parent, "frmTexto");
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

    /// Os componentes de uma instância do frmTexto (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmTextoComponents> {
        ui.form_components(root)
    }

    /// O frmTexto aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmTexto, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmTexto> {
        ui.form_instance(ui.find_path("frmTexto")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmTexto> {
        let form = ui.find_path("frmTexto")?;
        ui.form_instance_mut(form)
    }

    /// O Frame deste form com o nome (`None` se não há um Frame com ele).
    pub fn find_frame(&self, name: &str) -> Option<Frame> {
        match name {
            "frmCodificarQuadro" => Some(self.frmCodificarQuadro),
            "frmHashQuadro" => Some(self.frmHashQuadro),
            "frmJsonYamlQuadro" => Some(self.frmJsonYamlQuadro),
            "frmDiffQuadro" => Some(self.frmDiffQuadro),
            "frmRegexQuadro" => Some(self.frmRegexQuadro),
            _ => None,
        }
    }

    /// O Frame que disparou o evento (`None` se o `sender` não é um Frame deste form).
    pub fn sender_as_frame(&self, ui: &Ui, sender: ComponentId) -> Option<Frame> {
        self.find_frame(ui.name(sender)?)
    }

    /// O TabControl deste form com o nome (`None` se não há um TabControl com ele).
    pub fn find_tab_control(&self, name: &str) -> Option<TabControl> {
        match name {
            "tabFerramentas" => Some(self.tabFerramentas),
            _ => None,
        }
    }

    /// O TabControl que disparou o evento (`None` se o `sender` não é um TabControl deste form).
    pub fn sender_as_tab_control(&self, ui: &Ui, sender: ComponentId) -> Option<TabControl> {
        self.find_tab_control(ui.name(sender)?)
    }

    /// O TabItem deste form com o nome (`None` se não há um TabItem com ele).
    pub fn find_tab_item(&self, name: &str) -> Option<TabItem> {
        match name {
            "tabCodificar" => Some(self.tabCodificar),
            "tabHash" => Some(self.tabHash),
            "tabJsonYaml" => Some(self.tabJsonYaml),
            "tabDiff" => Some(self.tabDiff),
            "tabRegex" => Some(self.tabRegex),
            _ => None,
        }
    }

    /// O TabItem que disparou o evento (`None` se o `sender` não é um TabItem deste form).
    pub fn sender_as_tab_item(&self, ui: &Ui, sender: ComponentId) -> Option<TabItem> {
        self.find_tab_item(ui.name(sender)?)
    }
}
