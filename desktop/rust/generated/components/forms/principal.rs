
/// O form frmPrincipal: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmPrincipal {
    pub form: Form,
    pub tmrJanela: Timer,
    pub tmrErros: Timer,
    pub tmrAvisos: Timer,
    pub stoPreferencias: LocalStorage,
    pub mcpQa: McpServer,
    pub mcpQaCaptura: McpTool,
    pub mcpQaAvisos: McpTool,
    pub mcpQaFoco: McpTool,
    pub mcpQaNos: McpTool,
    pub mcpQaAbrirNo: McpTool,
    pub mcpQaFluxos: McpTool,
    pub scrNavegacao: ScrollBox,
    pub navFerramentas: NavigationRail,
    pub pnlCabecalho: Panel,
    pub btnTema: Button,
    pub pnlTitulos: Panel,
    pub lblTituloFerramenta: Label,
    pub lblDescricaoFerramenta: Label,
    pub pilhaFerramentas: FormStack,
    pub tstAvisos: ToastStack,
    pub pnlPaleta: Panel,
    pub cmdPaleta: CommandPalette,
    pub pnlAjuda: Panel,
    pub pnlAjudaTopo: Panel,
    pub btnFecharAjuda: Button,
    pub lblAjudaTitulo: Label,
    pub lblAtalhos: Label,
    pub evtAplicativo: ApplicationEvents,
    pub data: super::principal::Data,
}

/// Os componentes do frmPrincipal sem o estado, para o código fora dos handlers
/// (`FrmPrincipal::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmPrincipalComponents {
    pub form: Form,
    pub tmrJanela: Timer,
    pub tmrErros: Timer,
    pub tmrAvisos: Timer,
    pub stoPreferencias: LocalStorage,
    pub mcpQa: McpServer,
    pub mcpQaCaptura: McpTool,
    pub mcpQaAvisos: McpTool,
    pub mcpQaFoco: McpTool,
    pub mcpQaNos: McpTool,
    pub mcpQaAbrirNo: McpTool,
    pub mcpQaFluxos: McpTool,
    pub scrNavegacao: ScrollBox,
    pub navFerramentas: NavigationRail,
    pub pnlCabecalho: Panel,
    pub btnTema: Button,
    pub pnlTitulos: Panel,
    pub lblTituloFerramenta: Label,
    pub lblDescricaoFerramenta: Label,
    pub pilhaFerramentas: FormStack,
    pub tstAvisos: ToastStack,
    pub pnlPaleta: Panel,
    pub cmdPaleta: CommandPalette,
    pub pnlAjuda: Panel,
    pub pnlAjudaTopo: Panel,
    pub btnFecharAjuda: Button,
    pub lblAjudaTitulo: Label,
    pub lblAtalhos: Label,
    pub evtAplicativo: ApplicationEvents,
}

impl std::ops::Deref for FrmPrincipal {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmPrincipal {
    /// Monta a instância de um frmPrincipal recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            tmrJanela: Timer { id: handles::resolve(ui, root, "tmrJanela", "Timer", &mut problems) },
            tmrErros: Timer { id: handles::resolve(ui, root, "tmrErros", "Timer", &mut problems) },
            tmrAvisos: Timer { id: handles::resolve(ui, root, "tmrAvisos", "Timer", &mut problems) },
            stoPreferencias: LocalStorage { id: handles::resolve(ui, root, "stoPreferencias", "LocalStorage", &mut problems) },
            mcpQa: McpServer { id: handles::resolve(ui, root, "mcpQa", "McpServer", &mut problems) },
            mcpQaCaptura: McpTool { id: handles::resolve(ui, root, "mcpQaCaptura", "McpTool", &mut problems) },
            mcpQaAvisos: McpTool { id: handles::resolve(ui, root, "mcpQaAvisos", "McpTool", &mut problems) },
            mcpQaFoco: McpTool { id: handles::resolve(ui, root, "mcpQaFoco", "McpTool", &mut problems) },
            mcpQaNos: McpTool { id: handles::resolve(ui, root, "mcpQaNos", "McpTool", &mut problems) },
            mcpQaAbrirNo: McpTool { id: handles::resolve(ui, root, "mcpQaAbrirNo", "McpTool", &mut problems) },
            mcpQaFluxos: McpTool { id: handles::resolve(ui, root, "mcpQaFluxos", "McpTool", &mut problems) },
            scrNavegacao: ScrollBox { id: handles::resolve(ui, root, "scrNavegacao", "ScrollBox", &mut problems) },
            navFerramentas: NavigationRail { id: handles::resolve(ui, root, "navFerramentas", "NavigationRail", &mut problems) },
            pnlCabecalho: Panel { id: handles::resolve(ui, root, "pnlCabecalho", "Panel", &mut problems) },
            btnTema: Button { id: handles::resolve(ui, root, "btnTema", "Button", &mut problems) },
            pnlTitulos: Panel { id: handles::resolve(ui, root, "pnlTitulos", "Panel", &mut problems) },
            lblTituloFerramenta: Label { id: handles::resolve(ui, root, "lblTituloFerramenta", "Label", &mut problems) },
            lblDescricaoFerramenta: Label { id: handles::resolve(ui, root, "lblDescricaoFerramenta", "Label", &mut problems) },
            pilhaFerramentas: FormStack { id: handles::resolve(ui, root, "pilhaFerramentas", "FormStack", &mut problems) },
            tstAvisos: ToastStack { id: handles::resolve(ui, root, "tstAvisos", "ToastStack", &mut problems) },
            pnlPaleta: Panel { id: handles::resolve(ui, root, "pnlPaleta", "Panel", &mut problems) },
            cmdPaleta: CommandPalette { id: handles::resolve(ui, root, "cmdPaleta", "CommandPalette", &mut problems) },
            pnlAjuda: Panel { id: handles::resolve(ui, root, "pnlAjuda", "Panel", &mut problems) },
            pnlAjudaTopo: Panel { id: handles::resolve(ui, root, "pnlAjudaTopo", "Panel", &mut problems) },
            btnFecharAjuda: Button { id: handles::resolve(ui, root, "btnFecharAjuda", "Button", &mut problems) },
            lblAjudaTitulo: Label { id: handles::resolve(ui, root, "lblAjudaTitulo", "Label", &mut problems) },
            lblAtalhos: Label { id: handles::resolve(ui, root, "lblAtalhos", "Label", &mut problems) },
            evtAplicativo: ApplicationEvents { id: handles::resolve(ui, root, "evtAplicativo", "ApplicationEvents", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmPrincipal não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmPrincipalComponents {
            form: instance.form,
            tmrJanela: instance.tmrJanela,
            tmrErros: instance.tmrErros,
            tmrAvisos: instance.tmrAvisos,
            stoPreferencias: instance.stoPreferencias,
            mcpQa: instance.mcpQa,
            mcpQaCaptura: instance.mcpQaCaptura,
            mcpQaAvisos: instance.mcpQaAvisos,
            mcpQaFoco: instance.mcpQaFoco,
            mcpQaNos: instance.mcpQaNos,
            mcpQaAbrirNo: instance.mcpQaAbrirNo,
            mcpQaFluxos: instance.mcpQaFluxos,
            scrNavegacao: instance.scrNavegacao,
            navFerramentas: instance.navFerramentas,
            pnlCabecalho: instance.pnlCabecalho,
            btnTema: instance.btnTema,
            pnlTitulos: instance.pnlTitulos,
            lblTituloFerramenta: instance.lblTituloFerramenta,
            lblDescricaoFerramenta: instance.lblDescricaoFerramenta,
            pilhaFerramentas: instance.pilhaFerramentas,
            tstAvisos: instance.tstAvisos,
            pnlPaleta: instance.pnlPaleta,
            cmdPaleta: instance.cmdPaleta,
            pnlAjuda: instance.pnlAjuda,
            pnlAjudaTopo: instance.pnlAjudaTopo,
            btnFecharAjuda: instance.btnFecharAjuda,
            lblAjudaTitulo: instance.lblAjudaTitulo,
            lblAtalhos: instance.lblAtalhos,
            evtAplicativo: instance.evtAplicativo,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmPrincipal aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmPrincipal chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmPrincipalComponents> {
        ui.form_components(ui.find_path("frmPrincipal")?)
    }

    /// Cria o frmPrincipal (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmPrincipal")
    }

    /// Cria mais um frmPrincipal dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmPrincipal`, `frmPrincipal2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmPrincipalComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmPrincipal")?;
        let name = ui.free_name_in(parent, "frmPrincipal");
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

    /// Os componentes de uma instância do frmPrincipal (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmPrincipalComponents> {
        ui.form_components(root)
    }

    /// O frmPrincipal aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmPrincipal, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmPrincipal> {
        ui.form_instance(ui.find_path("frmPrincipal")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmPrincipal> {
        let form = ui.find_path("frmPrincipal")?;
        ui.form_instance_mut(form)
    }

    /// O ApplicationEvents deste form com o nome (`None` se não há um ApplicationEvents com ele).
    pub fn find_application_events(&self, name: &str) -> Option<ApplicationEvents> {
        match name {
            "evtAplicativo" => Some(self.evtAplicativo),
            _ => None,
        }
    }

    /// O ApplicationEvents que disparou o evento (`None` se o `sender` não é um ApplicationEvents deste form).
    pub fn sender_as_application_events(&self, ui: &Ui, sender: ComponentId) -> Option<ApplicationEvents> {
        self.find_application_events(ui.name(sender)?)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnTema" => Some(self.btnTema),
            "btnFecharAjuda" => Some(self.btnFecharAjuda),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O CommandPalette deste form com o nome (`None` se não há um CommandPalette com ele).
    pub fn find_command_palette(&self, name: &str) -> Option<CommandPalette> {
        match name {
            "cmdPaleta" => Some(self.cmdPaleta),
            _ => None,
        }
    }

    /// O CommandPalette que disparou o evento (`None` se o `sender` não é um CommandPalette deste form).
    pub fn sender_as_command_palette(&self, ui: &Ui, sender: ComponentId) -> Option<CommandPalette> {
        self.find_command_palette(ui.name(sender)?)
    }

    /// O FormStack deste form com o nome (`None` se não há um FormStack com ele).
    pub fn find_form_stack(&self, name: &str) -> Option<FormStack> {
        match name {
            "pilhaFerramentas" => Some(self.pilhaFerramentas),
            _ => None,
        }
    }

    /// O FormStack que disparou o evento (`None` se o `sender` não é um FormStack deste form).
    pub fn sender_as_form_stack(&self, ui: &Ui, sender: ComponentId) -> Option<FormStack> {
        self.find_form_stack(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblTituloFerramenta" => Some(self.lblTituloFerramenta),
            "lblDescricaoFerramenta" => Some(self.lblDescricaoFerramenta),
            "lblAjudaTitulo" => Some(self.lblAjudaTitulo),
            "lblAtalhos" => Some(self.lblAtalhos),
            _ => None,
        }
    }

    /// O Label que disparou o evento (`None` se o `sender` não é um Label deste form).
    pub fn sender_as_label(&self, ui: &Ui, sender: ComponentId) -> Option<Label> {
        self.find_label(ui.name(sender)?)
    }

    /// O LocalStorage deste form com o nome (`None` se não há um LocalStorage com ele).
    pub fn find_local_storage(&self, name: &str) -> Option<LocalStorage> {
        match name {
            "stoPreferencias" => Some(self.stoPreferencias),
            _ => None,
        }
    }

    /// O LocalStorage que disparou o evento (`None` se o `sender` não é um LocalStorage deste form).
    pub fn sender_as_local_storage(&self, ui: &Ui, sender: ComponentId) -> Option<LocalStorage> {
        self.find_local_storage(ui.name(sender)?)
    }

    /// O McpServer deste form com o nome (`None` se não há um McpServer com ele).
    pub fn find_mcp_server(&self, name: &str) -> Option<McpServer> {
        match name {
            "mcpQa" => Some(self.mcpQa),
            _ => None,
        }
    }

    /// O McpServer que disparou o evento (`None` se o `sender` não é um McpServer deste form).
    pub fn sender_as_mcp_server(&self, ui: &Ui, sender: ComponentId) -> Option<McpServer> {
        self.find_mcp_server(ui.name(sender)?)
    }

    /// O McpTool deste form com o nome (`None` se não há um McpTool com ele).
    pub fn find_mcp_tool(&self, name: &str) -> Option<McpTool> {
        match name {
            "mcpQaCaptura" => Some(self.mcpQaCaptura),
            "mcpQaAvisos" => Some(self.mcpQaAvisos),
            "mcpQaFoco" => Some(self.mcpQaFoco),
            "mcpQaNos" => Some(self.mcpQaNos),
            "mcpQaAbrirNo" => Some(self.mcpQaAbrirNo),
            "mcpQaFluxos" => Some(self.mcpQaFluxos),
            _ => None,
        }
    }

    /// O McpTool que disparou o evento (`None` se o `sender` não é um McpTool deste form).
    pub fn sender_as_mcp_tool(&self, ui: &Ui, sender: ComponentId) -> Option<McpTool> {
        self.find_mcp_tool(ui.name(sender)?)
    }

    /// O NavigationRail deste form com o nome (`None` se não há um NavigationRail com ele).
    pub fn find_navigation_rail(&self, name: &str) -> Option<NavigationRail> {
        match name {
            "navFerramentas" => Some(self.navFerramentas),
            _ => None,
        }
    }

    /// O NavigationRail que disparou o evento (`None` se o `sender` não é um NavigationRail deste form).
    pub fn sender_as_navigation_rail(&self, ui: &Ui, sender: ComponentId) -> Option<NavigationRail> {
        self.find_navigation_rail(ui.name(sender)?)
    }

    /// O Panel deste form com o nome (`None` se não há um Panel com ele).
    pub fn find_panel(&self, name: &str) -> Option<Panel> {
        match name {
            "pnlCabecalho" => Some(self.pnlCabecalho),
            "pnlTitulos" => Some(self.pnlTitulos),
            "pnlPaleta" => Some(self.pnlPaleta),
            "pnlAjuda" => Some(self.pnlAjuda),
            "pnlAjudaTopo" => Some(self.pnlAjudaTopo),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }

    /// O ScrollBox deste form com o nome (`None` se não há um ScrollBox com ele).
    pub fn find_scroll_box(&self, name: &str) -> Option<ScrollBox> {
        match name {
            "scrNavegacao" => Some(self.scrNavegacao),
            _ => None,
        }
    }

    /// O ScrollBox que disparou o evento (`None` se o `sender` não é um ScrollBox deste form).
    pub fn sender_as_scroll_box(&self, ui: &Ui, sender: ComponentId) -> Option<ScrollBox> {
        self.find_scroll_box(ui.name(sender)?)
    }

    /// O Timer deste form com o nome (`None` se não há um Timer com ele).
    pub fn find_timer(&self, name: &str) -> Option<Timer> {
        match name {
            "tmrJanela" => Some(self.tmrJanela),
            "tmrErros" => Some(self.tmrErros),
            "tmrAvisos" => Some(self.tmrAvisos),
            _ => None,
        }
    }

    /// O Timer que disparou o evento (`None` se o `sender` não é um Timer deste form).
    pub fn sender_as_timer(&self, ui: &Ui, sender: ComponentId) -> Option<Timer> {
        self.find_timer(ui.name(sender)?)
    }

    /// O ToastStack deste form com o nome (`None` se não há um ToastStack com ele).
    pub fn find_toast_stack(&self, name: &str) -> Option<ToastStack> {
        match name {
            "tstAvisos" => Some(self.tstAvisos),
            _ => None,
        }
    }

    /// O ToastStack que disparou o evento (`None` se o `sender` não é um ToastStack deste form).
    pub fn sender_as_toast_stack(&self, ui: &Ui, sender: ComponentId) -> Option<ToastStack> {
        self.find_toast_stack(ui.name(sender)?)
    }
}
