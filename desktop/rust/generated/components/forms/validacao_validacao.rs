
/// O form frmValidacao: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmValidacao {
    pub form: Form,
    pub tabFerramentas: TabControl,
    pub tabDocumentos: TabItem,
    pub frmDocumentosQuadro: Frame,
    pub tabJwt: TabItem,
    pub frmJwtQuadro: Frame,
    pub tabCron: TabItem,
    pub frmCronQuadro: Frame,
    pub data: super::validacao_validacao::Data,
}

/// Os componentes do frmValidacao sem o estado, para o código fora dos handlers
/// (`FrmValidacao::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmValidacaoComponents {
    pub form: Form,
    pub tabFerramentas: TabControl,
    pub tabDocumentos: TabItem,
    pub frmDocumentosQuadro: Frame,
    pub tabJwt: TabItem,
    pub frmJwtQuadro: Frame,
    pub tabCron: TabItem,
    pub frmCronQuadro: Frame,
}

impl std::ops::Deref for FrmValidacao {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmValidacao {
    /// Monta a instância de um frmValidacao recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            tabFerramentas: TabControl { id: handles::resolve(ui, root, "tabFerramentas", "TabControl", &mut problems) },
            tabDocumentos: TabItem { id: handles::resolve(ui, root, "tabDocumentos", "TabItem", &mut problems) },
            frmDocumentosQuadro: Frame { id: handles::resolve(ui, root, "frmDocumentosQuadro", "Frame", &mut problems) },
            tabJwt: TabItem { id: handles::resolve(ui, root, "tabJwt", "TabItem", &mut problems) },
            frmJwtQuadro: Frame { id: handles::resolve(ui, root, "frmJwtQuadro", "Frame", &mut problems) },
            tabCron: TabItem { id: handles::resolve(ui, root, "tabCron", "TabItem", &mut problems) },
            frmCronQuadro: Frame { id: handles::resolve(ui, root, "frmCronQuadro", "Frame", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmValidacao não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmValidacaoComponents {
            form: instance.form,
            tabFerramentas: instance.tabFerramentas,
            tabDocumentos: instance.tabDocumentos,
            frmDocumentosQuadro: instance.frmDocumentosQuadro,
            tabJwt: instance.tabJwt,
            frmJwtQuadro: instance.frmJwtQuadro,
            tabCron: instance.tabCron,
            frmCronQuadro: instance.frmCronQuadro,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmValidacao aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmValidacao chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmValidacaoComponents> {
        ui.form_components(ui.find_path("frmValidacao")?)
    }

    /// Cria o frmValidacao (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmValidacao")
    }

    /// Cria mais um frmValidacao dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmValidacao`, `frmValidacao2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmValidacaoComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmValidacao")?;
        let name = ui.free_name_in(parent, "frmValidacao");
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

    /// Os componentes de uma instância do frmValidacao (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmValidacaoComponents> {
        ui.form_components(root)
    }

    /// O frmValidacao aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmValidacao, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmValidacao> {
        ui.form_instance(ui.find_path("frmValidacao")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmValidacao> {
        let form = ui.find_path("frmValidacao")?;
        ui.form_instance_mut(form)
    }

    /// O Frame deste form com o nome (`None` se não há um Frame com ele).
    pub fn find_frame(&self, name: &str) -> Option<Frame> {
        match name {
            "frmDocumentosQuadro" => Some(self.frmDocumentosQuadro),
            "frmJwtQuadro" => Some(self.frmJwtQuadro),
            "frmCronQuadro" => Some(self.frmCronQuadro),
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
            "tabDocumentos" => Some(self.tabDocumentos),
            "tabJwt" => Some(self.tabJwt),
            "tabCron" => Some(self.tabCron),
            _ => None,
        }
    }

    /// O TabItem que disparou o evento (`None` se o `sender` não é um TabItem deste form).
    pub fn sender_as_tab_item(&self, ui: &Ui, sender: ComponentId) -> Option<TabItem> {
        self.find_tab_item(ui.name(sender)?)
    }
}
