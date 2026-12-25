
/// O form frmRtsp: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmRtsp {
    pub form: Form,
    pub tmrVigia: Timer,
    pub tmrAoVivo: Timer,
    pub dlgSalvarFoto: SaveDialog,
    pub stoCameras: LocalStorage,
    pub pnlEndereco: Panel,
    pub edtUrl: Edit,
    pub btnTestar: Button,
    pub btnAoVivo: Button,
    pub pnlLateral: Panel,
    pub lblDiagnostico: Label,
    pub memDiagnostico: Memo,
    pub pnlPtz: Panel,
    pub lblPtz: Label,
    pub lblPtzEstado: Label,
    pub pnlPortaOnvif: Panel,
    pub edtPortaOnvif: Edit,
    pub btnDescobrir: Button,
    pub grdPtz: GridLayout,
    pub btnPtzNoroEste: Button,
    pub btnPtzCima: Button,
    pub btnPtzNorDeste: Button,
    pub btnPtzEsquerda: Button,
    pub btnPtzParar: Button,
    pub btnPtzDireita: Button,
    pub btnPtzSudoEste: Button,
    pub btnPtzBaixo: Button,
    pub btnPtzSudEste: Button,
    pub trkVelocidade: TrackBar,
    pub chkSom: CheckBox,
    pub pnlCorpo: Panel,
    pub pnlSalvas: Panel,
    pub cmbSalvas: ComboBox,
    pub btnSalvar: Button,
    pub btnRemover: Button,
    pub pnlSenha: Panel,
    pub chkLembrarSenha: CheckBox,
    pub pnlHttp: FlowLayout,
    pub lblHttp: Label,
    pub nbxPortaHttp: NumberBox,
    pub btnFoto: Button,
    pub btnMjpeg: Button,
    pub btnSalvarFoto: Button,
    pub pnlZoom: FlowLayout,
    pub lblZoom: Label,
    pub trkZoom: TrackBar,
    pub lblPan: Label,
    pub trkPanX: TrackBar,
    pub trkPanY: TrackBar,
    pub estVazio: EmptyState,
    pub pnlVideo: Panel,
    pub vidCamera: VideoPlayer,
    pub imgFoto: Image,
    pub tmrProgresso: Timer,
    pub data: super::rtsp_rtsp::Data,
}

/// Os componentes do frmRtsp sem o estado, para o código fora dos handlers
/// (`FrmRtsp::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmRtspComponents {
    pub form: Form,
    pub tmrVigia: Timer,
    pub tmrAoVivo: Timer,
    pub dlgSalvarFoto: SaveDialog,
    pub stoCameras: LocalStorage,
    pub pnlEndereco: Panel,
    pub edtUrl: Edit,
    pub btnTestar: Button,
    pub btnAoVivo: Button,
    pub pnlLateral: Panel,
    pub lblDiagnostico: Label,
    pub memDiagnostico: Memo,
    pub pnlPtz: Panel,
    pub lblPtz: Label,
    pub lblPtzEstado: Label,
    pub pnlPortaOnvif: Panel,
    pub edtPortaOnvif: Edit,
    pub btnDescobrir: Button,
    pub grdPtz: GridLayout,
    pub btnPtzNoroEste: Button,
    pub btnPtzCima: Button,
    pub btnPtzNorDeste: Button,
    pub btnPtzEsquerda: Button,
    pub btnPtzParar: Button,
    pub btnPtzDireita: Button,
    pub btnPtzSudoEste: Button,
    pub btnPtzBaixo: Button,
    pub btnPtzSudEste: Button,
    pub trkVelocidade: TrackBar,
    pub chkSom: CheckBox,
    pub pnlCorpo: Panel,
    pub pnlSalvas: Panel,
    pub cmbSalvas: ComboBox,
    pub btnSalvar: Button,
    pub btnRemover: Button,
    pub pnlSenha: Panel,
    pub chkLembrarSenha: CheckBox,
    pub pnlHttp: FlowLayout,
    pub lblHttp: Label,
    pub nbxPortaHttp: NumberBox,
    pub btnFoto: Button,
    pub btnMjpeg: Button,
    pub btnSalvarFoto: Button,
    pub pnlZoom: FlowLayout,
    pub lblZoom: Label,
    pub trkZoom: TrackBar,
    pub lblPan: Label,
    pub trkPanX: TrackBar,
    pub trkPanY: TrackBar,
    pub estVazio: EmptyState,
    pub pnlVideo: Panel,
    pub vidCamera: VideoPlayer,
    pub imgFoto: Image,
    pub tmrProgresso: Timer,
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
            tmrVigia: Timer { id: handles::resolve(ui, root, "tmrVigia", "Timer", &mut problems) },
            tmrAoVivo: Timer { id: handles::resolve(ui, root, "tmrAoVivo", "Timer", &mut problems) },
            dlgSalvarFoto: SaveDialog { id: handles::resolve(ui, root, "dlgSalvarFoto", "SaveDialog", &mut problems) },
            stoCameras: LocalStorage { id: handles::resolve(ui, root, "stoCameras", "LocalStorage", &mut problems) },
            pnlEndereco: Panel { id: handles::resolve(ui, root, "pnlEndereco", "Panel", &mut problems) },
            edtUrl: Edit { id: handles::resolve(ui, root, "edtUrl", "Edit", &mut problems) },
            btnTestar: Button { id: handles::resolve(ui, root, "btnTestar", "Button", &mut problems) },
            btnAoVivo: Button { id: handles::resolve(ui, root, "btnAoVivo", "Button", &mut problems) },
            pnlLateral: Panel { id: handles::resolve(ui, root, "pnlLateral", "Panel", &mut problems) },
            lblDiagnostico: Label { id: handles::resolve(ui, root, "lblDiagnostico", "Label", &mut problems) },
            memDiagnostico: Memo { id: handles::resolve(ui, root, "memDiagnostico", "Memo", &mut problems) },
            pnlPtz: Panel { id: handles::resolve(ui, root, "pnlPtz", "Panel", &mut problems) },
            lblPtz: Label { id: handles::resolve(ui, root, "lblPtz", "Label", &mut problems) },
            lblPtzEstado: Label { id: handles::resolve(ui, root, "lblPtzEstado", "Label", &mut problems) },
            pnlPortaOnvif: Panel { id: handles::resolve(ui, root, "pnlPortaOnvif", "Panel", &mut problems) },
            edtPortaOnvif: Edit { id: handles::resolve(ui, root, "edtPortaOnvif", "Edit", &mut problems) },
            btnDescobrir: Button { id: handles::resolve(ui, root, "btnDescobrir", "Button", &mut problems) },
            grdPtz: GridLayout { id: handles::resolve(ui, root, "grdPtz", "GridLayout", &mut problems) },
            btnPtzNoroEste: Button { id: handles::resolve(ui, root, "btnPtzNoroEste", "Button", &mut problems) },
            btnPtzCima: Button { id: handles::resolve(ui, root, "btnPtzCima", "Button", &mut problems) },
            btnPtzNorDeste: Button { id: handles::resolve(ui, root, "btnPtzNorDeste", "Button", &mut problems) },
            btnPtzEsquerda: Button { id: handles::resolve(ui, root, "btnPtzEsquerda", "Button", &mut problems) },
            btnPtzParar: Button { id: handles::resolve(ui, root, "btnPtzParar", "Button", &mut problems) },
            btnPtzDireita: Button { id: handles::resolve(ui, root, "btnPtzDireita", "Button", &mut problems) },
            btnPtzSudoEste: Button { id: handles::resolve(ui, root, "btnPtzSudoEste", "Button", &mut problems) },
            btnPtzBaixo: Button { id: handles::resolve(ui, root, "btnPtzBaixo", "Button", &mut problems) },
            btnPtzSudEste: Button { id: handles::resolve(ui, root, "btnPtzSudEste", "Button", &mut problems) },
            trkVelocidade: TrackBar { id: handles::resolve(ui, root, "trkVelocidade", "TrackBar", &mut problems) },
            chkSom: CheckBox { id: handles::resolve(ui, root, "chkSom", "CheckBox", &mut problems) },
            pnlCorpo: Panel { id: handles::resolve(ui, root, "pnlCorpo", "Panel", &mut problems) },
            pnlSalvas: Panel { id: handles::resolve(ui, root, "pnlSalvas", "Panel", &mut problems) },
            cmbSalvas: ComboBox { id: handles::resolve(ui, root, "cmbSalvas", "ComboBox", &mut problems) },
            btnSalvar: Button { id: handles::resolve(ui, root, "btnSalvar", "Button", &mut problems) },
            btnRemover: Button { id: handles::resolve(ui, root, "btnRemover", "Button", &mut problems) },
            pnlSenha: Panel { id: handles::resolve(ui, root, "pnlSenha", "Panel", &mut problems) },
            chkLembrarSenha: CheckBox { id: handles::resolve(ui, root, "chkLembrarSenha", "CheckBox", &mut problems) },
            pnlHttp: FlowLayout { id: handles::resolve(ui, root, "pnlHttp", "FlowLayout", &mut problems) },
            lblHttp: Label { id: handles::resolve(ui, root, "lblHttp", "Label", &mut problems) },
            nbxPortaHttp: NumberBox { id: handles::resolve(ui, root, "nbxPortaHttp", "NumberBox", &mut problems) },
            btnFoto: Button { id: handles::resolve(ui, root, "btnFoto", "Button", &mut problems) },
            btnMjpeg: Button { id: handles::resolve(ui, root, "btnMjpeg", "Button", &mut problems) },
            btnSalvarFoto: Button { id: handles::resolve(ui, root, "btnSalvarFoto", "Button", &mut problems) },
            pnlZoom: FlowLayout { id: handles::resolve(ui, root, "pnlZoom", "FlowLayout", &mut problems) },
            lblZoom: Label { id: handles::resolve(ui, root, "lblZoom", "Label", &mut problems) },
            trkZoom: TrackBar { id: handles::resolve(ui, root, "trkZoom", "TrackBar", &mut problems) },
            lblPan: Label { id: handles::resolve(ui, root, "lblPan", "Label", &mut problems) },
            trkPanX: TrackBar { id: handles::resolve(ui, root, "trkPanX", "TrackBar", &mut problems) },
            trkPanY: TrackBar { id: handles::resolve(ui, root, "trkPanY", "TrackBar", &mut problems) },
            estVazio: EmptyState { id: handles::resolve(ui, root, "estVazio", "EmptyState", &mut problems) },
            pnlVideo: Panel { id: handles::resolve(ui, root, "pnlVideo", "Panel", &mut problems) },
            vidCamera: VideoPlayer { id: handles::resolve(ui, root, "vidCamera", "VideoPlayer", &mut problems) },
            imgFoto: Image { id: handles::resolve(ui, root, "imgFoto", "Image", &mut problems) },
            tmrProgresso: Timer { id: handles::resolve(ui, root, "tmrProgresso", "Timer", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmRtsp não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmRtspComponents {
            form: instance.form,
            tmrVigia: instance.tmrVigia,
            tmrAoVivo: instance.tmrAoVivo,
            dlgSalvarFoto: instance.dlgSalvarFoto,
            stoCameras: instance.stoCameras,
            pnlEndereco: instance.pnlEndereco,
            edtUrl: instance.edtUrl,
            btnTestar: instance.btnTestar,
            btnAoVivo: instance.btnAoVivo,
            pnlLateral: instance.pnlLateral,
            lblDiagnostico: instance.lblDiagnostico,
            memDiagnostico: instance.memDiagnostico,
            pnlPtz: instance.pnlPtz,
            lblPtz: instance.lblPtz,
            lblPtzEstado: instance.lblPtzEstado,
            pnlPortaOnvif: instance.pnlPortaOnvif,
            edtPortaOnvif: instance.edtPortaOnvif,
            btnDescobrir: instance.btnDescobrir,
            grdPtz: instance.grdPtz,
            btnPtzNoroEste: instance.btnPtzNoroEste,
            btnPtzCima: instance.btnPtzCima,
            btnPtzNorDeste: instance.btnPtzNorDeste,
            btnPtzEsquerda: instance.btnPtzEsquerda,
            btnPtzParar: instance.btnPtzParar,
            btnPtzDireita: instance.btnPtzDireita,
            btnPtzSudoEste: instance.btnPtzSudoEste,
            btnPtzBaixo: instance.btnPtzBaixo,
            btnPtzSudEste: instance.btnPtzSudEste,
            trkVelocidade: instance.trkVelocidade,
            chkSom: instance.chkSom,
            pnlCorpo: instance.pnlCorpo,
            pnlSalvas: instance.pnlSalvas,
            cmbSalvas: instance.cmbSalvas,
            btnSalvar: instance.btnSalvar,
            btnRemover: instance.btnRemover,
            pnlSenha: instance.pnlSenha,
            chkLembrarSenha: instance.chkLembrarSenha,
            pnlHttp: instance.pnlHttp,
            lblHttp: instance.lblHttp,
            nbxPortaHttp: instance.nbxPortaHttp,
            btnFoto: instance.btnFoto,
            btnMjpeg: instance.btnMjpeg,
            btnSalvarFoto: instance.btnSalvarFoto,
            pnlZoom: instance.pnlZoom,
            lblZoom: instance.lblZoom,
            trkZoom: instance.trkZoom,
            lblPan: instance.lblPan,
            trkPanX: instance.trkPanX,
            trkPanY: instance.trkPanY,
            estVazio: instance.estVazio,
            pnlVideo: instance.pnlVideo,
            vidCamera: instance.vidCamera,
            imgFoto: instance.imgFoto,
            tmrProgresso: instance.tmrProgresso,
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

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnTestar" => Some(self.btnTestar),
            "btnAoVivo" => Some(self.btnAoVivo),
            "btnDescobrir" => Some(self.btnDescobrir),
            "btnPtzNoroEste" => Some(self.btnPtzNoroEste),
            "btnPtzCima" => Some(self.btnPtzCima),
            "btnPtzNorDeste" => Some(self.btnPtzNorDeste),
            "btnPtzEsquerda" => Some(self.btnPtzEsquerda),
            "btnPtzParar" => Some(self.btnPtzParar),
            "btnPtzDireita" => Some(self.btnPtzDireita),
            "btnPtzSudoEste" => Some(self.btnPtzSudoEste),
            "btnPtzBaixo" => Some(self.btnPtzBaixo),
            "btnPtzSudEste" => Some(self.btnPtzSudEste),
            "btnSalvar" => Some(self.btnSalvar),
            "btnRemover" => Some(self.btnRemover),
            "btnFoto" => Some(self.btnFoto),
            "btnMjpeg" => Some(self.btnMjpeg),
            "btnSalvarFoto" => Some(self.btnSalvarFoto),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O CheckBox deste form com o nome (`None` se não há um CheckBox com ele).
    pub fn find_check_box(&self, name: &str) -> Option<CheckBox> {
        match name {
            "chkSom" => Some(self.chkSom),
            "chkLembrarSenha" => Some(self.chkLembrarSenha),
            _ => None,
        }
    }

    /// O CheckBox que disparou o evento (`None` se o `sender` não é um CheckBox deste form).
    pub fn sender_as_check_box(&self, ui: &Ui, sender: ComponentId) -> Option<CheckBox> {
        self.find_check_box(ui.name(sender)?)
    }

    /// O ComboBox deste form com o nome (`None` se não há um ComboBox com ele).
    pub fn find_combo_box(&self, name: &str) -> Option<ComboBox> {
        match name {
            "cmbSalvas" => Some(self.cmbSalvas),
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
            "edtUrl" => Some(self.edtUrl),
            "edtPortaOnvif" => Some(self.edtPortaOnvif),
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
            "pnlHttp" => Some(self.pnlHttp),
            "pnlZoom" => Some(self.pnlZoom),
            _ => None,
        }
    }

    /// O FlowLayout que disparou o evento (`None` se o `sender` não é um FlowLayout deste form).
    pub fn sender_as_flow_layout(&self, ui: &Ui, sender: ComponentId) -> Option<FlowLayout> {
        self.find_flow_layout(ui.name(sender)?)
    }

    /// O GridLayout deste form com o nome (`None` se não há um GridLayout com ele).
    pub fn find_grid_layout(&self, name: &str) -> Option<GridLayout> {
        match name {
            "grdPtz" => Some(self.grdPtz),
            _ => None,
        }
    }

    /// O GridLayout que disparou o evento (`None` se o `sender` não é um GridLayout deste form).
    pub fn sender_as_grid_layout(&self, ui: &Ui, sender: ComponentId) -> Option<GridLayout> {
        self.find_grid_layout(ui.name(sender)?)
    }

    /// O Image deste form com o nome (`None` se não há um Image com ele).
    pub fn find_image(&self, name: &str) -> Option<Image> {
        match name {
            "imgFoto" => Some(self.imgFoto),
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
            "lblDiagnostico" => Some(self.lblDiagnostico),
            "lblPtz" => Some(self.lblPtz),
            "lblPtzEstado" => Some(self.lblPtzEstado),
            "lblHttp" => Some(self.lblHttp),
            "lblZoom" => Some(self.lblZoom),
            "lblPan" => Some(self.lblPan),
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
            "stoCameras" => Some(self.stoCameras),
            _ => None,
        }
    }

    /// O LocalStorage que disparou o evento (`None` se o `sender` não é um LocalStorage deste form).
    pub fn sender_as_local_storage(&self, ui: &Ui, sender: ComponentId) -> Option<LocalStorage> {
        self.find_local_storage(ui.name(sender)?)
    }

    /// O Memo deste form com o nome (`None` se não há um Memo com ele).
    pub fn find_memo(&self, name: &str) -> Option<Memo> {
        match name {
            "memDiagnostico" => Some(self.memDiagnostico),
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
            "nbxPortaHttp" => Some(self.nbxPortaHttp),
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
            "pnlEndereco" => Some(self.pnlEndereco),
            "pnlLateral" => Some(self.pnlLateral),
            "pnlPtz" => Some(self.pnlPtz),
            "pnlPortaOnvif" => Some(self.pnlPortaOnvif),
            "pnlCorpo" => Some(self.pnlCorpo),
            "pnlSalvas" => Some(self.pnlSalvas),
            "pnlSenha" => Some(self.pnlSenha),
            "pnlVideo" => Some(self.pnlVideo),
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
            "dlgSalvarFoto" => Some(self.dlgSalvarFoto),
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
            "tmrVigia" => Some(self.tmrVigia),
            "tmrAoVivo" => Some(self.tmrAoVivo),
            "tmrProgresso" => Some(self.tmrProgresso),
            _ => None,
        }
    }

    /// O Timer que disparou o evento (`None` se o `sender` não é um Timer deste form).
    pub fn sender_as_timer(&self, ui: &Ui, sender: ComponentId) -> Option<Timer> {
        self.find_timer(ui.name(sender)?)
    }

    /// O TrackBar deste form com o nome (`None` se não há um TrackBar com ele).
    pub fn find_track_bar(&self, name: &str) -> Option<TrackBar> {
        match name {
            "trkVelocidade" => Some(self.trkVelocidade),
            "trkZoom" => Some(self.trkZoom),
            "trkPanX" => Some(self.trkPanX),
            "trkPanY" => Some(self.trkPanY),
            _ => None,
        }
    }

    /// O TrackBar que disparou o evento (`None` se o `sender` não é um TrackBar deste form).
    pub fn sender_as_track_bar(&self, ui: &Ui, sender: ComponentId) -> Option<TrackBar> {
        self.find_track_bar(ui.name(sender)?)
    }

    /// O VideoPlayer deste form com o nome (`None` se não há um VideoPlayer com ele).
    pub fn find_video_player(&self, name: &str) -> Option<VideoPlayer> {
        match name {
            "vidCamera" => Some(self.vidCamera),
            _ => None,
        }
    }

    /// O VideoPlayer que disparou o evento (`None` se o `sender` não é um VideoPlayer deste form).
    pub fn sender_as_video_player(&self, ui: &Ui, sender: ComponentId) -> Option<VideoPlayer> {
        self.find_video_player(ui.name(sender)?)
    }
}
