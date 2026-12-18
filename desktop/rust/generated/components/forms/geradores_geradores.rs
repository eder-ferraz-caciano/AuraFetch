
/// O form frmGeradores: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmGeradores {
    pub form: Form,
    pub tabFerramentas: TabControl,
    pub tabUuid: TabItem,
    pub frmUuidQuadro: Frame,
    pub tabSenha: TabItem,
    pub frmSenhaQuadro: Frame,
    pub tabCodigos: TabItem,
    pub frmCodigosQuadro: Frame,
    pub data: super::geradores_geradores::Data,
}

/// Os componentes do frmGeradores sem o estado, para o código fora dos handlers
/// (`FrmGeradores::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmGeradoresComponents {
    pub form: Form,
    pub tabFerramentas: TabControl,
    pub tabUuid: TabItem,
    pub frmUuidQuadro: Frame,
    pub tabSenha: TabItem,
    pub frmSenhaQuadro: Frame,
    pub tabCodigos: TabItem,
    pub frmCodigosQuadro: Frame,
}

impl std::ops::Deref for FrmGeradores {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmGeradores {
    /// Monta a instância de um frmGeradores recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            tabFerramentas: TabControl { id: handles::resolve(ui, root, "tabFerramentas", "TabControl", &mut problems) },
            tabUuid: TabItem { id: handles::resolve(ui, root, "tabUuid", "TabItem", &mut problems) },
            frmUuidQuadro: Frame { id: handles::resolve(ui, root, "frmUuidQuadro", "Frame", &mut problems) },
            tabSenha: TabItem { id: handles::resolve(ui, root, "tabSenha", "TabItem", &mut problems) },
            frmSenhaQuadro: Frame { id: handles::resolve(ui, root, "frmSenhaQuadro", "Frame", &mut problems) },
            tabCodigos: TabItem { id: handles::resolve(ui, root, "tabCodigos", "TabItem", &mut problems) },
            frmCodigosQuadro: Frame { id: handles::resolve(ui, root, "frmCodigosQuadro", "Frame", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmGeradores não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmGeradoresComponents {
            form: instance.form,
            tabFerramentas: instance.tabFerramentas,
            tabUuid: instance.tabUuid,
            frmUuidQuadro: instance.frmUuidQuadro,
            tabSenha: instance.tabSenha,
            frmSenhaQuadro: instance.frmSenhaQuadro,
            tabCodigos: instance.tabCodigos,
            frmCodigosQuadro: instance.frmCodigosQuadro,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmGeradores aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmGeradores chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmGeradoresComponents> {
        ui.form_components(ui.find_path("frmGeradores")?)
    }

    /// Cria o frmGeradores (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmGeradores")
    }

    /// Cria mais um frmGeradores dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmGeradores`, `frmGeradores2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmGeradoresComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmGeradores")?;
        let name = ui.free_name_in(parent, "frmGeradores");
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

    /// Os componentes de uma instância do frmGeradores (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmGeradoresComponents> {
        ui.form_components(root)
    }

    /// O frmGeradores aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmGeradores, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmGeradores> {
        ui.form_instance(ui.find_path("frmGeradores")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmGeradores> {
        let form = ui.find_path("frmGeradores")?;
        ui.form_instance_mut(form)
    }

    /// O Frame deste form com o nome (`None` se não há um Frame com ele).
    pub fn find_frame(&self, name: &str) -> Option<Frame> {
        match name {
            "frmUuidQuadro" => Some(self.frmUuidQuadro),
            "frmSenhaQuadro" => Some(self.frmSenhaQuadro),
            "frmCodigosQuadro" => Some(self.frmCodigosQuadro),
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
            "tabUuid" => Some(self.tabUuid),
            "tabSenha" => Some(self.tabSenha),
            "tabCodigos" => Some(self.tabCodigos),
            _ => None,
        }
    }

    /// O TabItem que disparou o evento (`None` se o `sender` não é um TabItem deste form).
    pub fn sender_as_tab_item(&self, ui: &Ui, sender: ComponentId) -> Option<TabItem> {
        self.find_tab_item(ui.name(sender)?)
    }
}
