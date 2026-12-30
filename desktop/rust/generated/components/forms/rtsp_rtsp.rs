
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
    pub pnlBotoesVideo: Panel,
    pub btnAoVivo: Button,
    pub btnTestar: Button,
    pub pnlLateral: Panel,
    pub tabLateral: TabControl,
    pub tabDiagnostico: TabItem,
    pub memDiagnostico: Memo,
    pub tabDeteccao: TabItem,
    pub scrDeteccao: ScrollBox,
    pub chkDetectar: CheckBox,
    pub lblDetStatus: Label,
    pub lblClasses: Label,
    pub pnlClasses: FlowLayout,
    pub chkPessoas: CheckBox,
    pub chkVeiculos: CheckBox,
    pub chkAnimais: CheckBox,
    pub chkOutros: CheckBox,
    pub lblConfianca: Label,
    pub trkConfianca: TrackBar,
    pub lblZonas: Label,
    pub pnlZonas: FlowLayout,
    pub btnZona: Button,
    pub btnApagarZonas: Button,
    pub lblZonasDica: Label,
    pub tabAlertas: TabItem,
    pub imgAlerta: Image,
    pub pnlAlertasBotoes: Panel,
    pub btnAbrirEventos: Button,
    pub btnApagarAlertas: Button,
    pub lstAlertas: ListBox,
    pub tabPtz: TabItem,
    pub pnlPtz: Panel,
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
    pub pnlAoVivo: FlowLayout,
    pub lblImagem: Label,
    pub cmbQualidade: ComboBox,
    pub btnFotoVideo: Button,
    pub lblNoAr: Label,
    pub estVazio: EmptyState,
    pub pnlVideo: Panel,
    pub vidCamera: VideoPlayer,
    pub imgFoto: Image,
    pub tmrDeteccao: Timer,
    pub ntfAlerta: Notification,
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
    pub pnlBotoesVideo: Panel,
    pub btnAoVivo: Button,
    pub btnTestar: Button,
    pub pnlLateral: Panel,
    pub tabLateral: TabControl,
    pub tabDiagnostico: TabItem,
    pub memDiagnostico: Memo,
    pub tabDeteccao: TabItem,
    pub scrDeteccao: ScrollBox,
    pub chkDetectar: CheckBox,
    pub lblDetStatus: Label,
    pub lblClasses: Label,
    pub pnlClasses: FlowLayout,
    pub chkPessoas: CheckBox,
    pub chkVeiculos: CheckBox,
    pub chkAnimais: CheckBox,
    pub chkOutros: CheckBox,
    pub lblConfianca: Label,
    pub trkConfianca: TrackBar,
    pub lblZonas: Label,
    pub pnlZonas: FlowLayout,
    pub btnZona: Button,
    pub btnApagarZonas: Button,
    pub lblZonasDica: Label,
    pub tabAlertas: TabItem,
    pub imgAlerta: Image,
    pub pnlAlertasBotoes: Panel,
    pub btnAbrirEventos: Button,
    pub btnApagarAlertas: Button,
    pub lstAlertas: ListBox,
    pub tabPtz: TabItem,
    pub pnlPtz: Panel,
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
    pub pnlAoVivo: FlowLayout,
    pub lblImagem: Label,
    pub cmbQualidade: ComboBox,
    pub btnFotoVideo: Button,
    pub lblNoAr: Label,
    pub estVazio: EmptyState,
    pub pnlVideo: Panel,
    pub vidCamera: VideoPlayer,
    pub imgFoto: Image,
    pub tmrDeteccao: Timer,
    pub ntfAlerta: Notification,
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
            pnlBotoesVideo: Panel { id: handles::resolve(ui, root, "pnlBotoesVideo", "Panel", &mut problems) },
            btnAoVivo: Button { id: handles::resolve(ui, root, "btnAoVivo", "Button", &mut problems) },
            btnTestar: Button { id: handles::resolve(ui, root, "btnTestar", "Button", &mut problems) },
            pnlLateral: Panel { id: handles::resolve(ui, root, "pnlLateral", "Panel", &mut problems) },
            tabLateral: TabControl { id: handles::resolve(ui, root, "tabLateral", "TabControl", &mut problems) },
            tabDiagnostico: TabItem { id: handles::resolve(ui, root, "tabDiagnostico", "TabItem", &mut problems) },
            memDiagnostico: Memo { id: handles::resolve(ui, root, "memDiagnostico", "Memo", &mut problems) },
            tabDeteccao: TabItem { id: handles::resolve(ui, root, "tabDeteccao", "TabItem", &mut problems) },
            scrDeteccao: ScrollBox { id: handles::resolve(ui, root, "scrDeteccao", "ScrollBox", &mut problems) },
            chkDetectar: CheckBox { id: handles::resolve(ui, root, "chkDetectar", "CheckBox", &mut problems) },
            lblDetStatus: Label { id: handles::resolve(ui, root, "lblDetStatus", "Label", &mut problems) },
            lblClasses: Label { id: handles::resolve(ui, root, "lblClasses", "Label", &mut problems) },
            pnlClasses: FlowLayout { id: handles::resolve(ui, root, "pnlClasses", "FlowLayout", &mut problems) },
            chkPessoas: CheckBox { id: handles::resolve(ui, root, "chkPessoas", "CheckBox", &mut problems) },
            chkVeiculos: CheckBox { id: handles::resolve(ui, root, "chkVeiculos", "CheckBox", &mut problems) },
            chkAnimais: CheckBox { id: handles::resolve(ui, root, "chkAnimais", "CheckBox", &mut problems) },
            chkOutros: CheckBox { id: handles::resolve(ui, root, "chkOutros", "CheckBox", &mut problems) },
            lblConfianca: Label { id: handles::resolve(ui, root, "lblConfianca", "Label", &mut problems) },
            trkConfianca: TrackBar { id: handles::resolve(ui, root, "trkConfianca", "TrackBar", &mut problems) },
            lblZonas: Label { id: handles::resolve(ui, root, "lblZonas", "Label", &mut problems) },
            pnlZonas: FlowLayout { id: handles::resolve(ui, root, "pnlZonas", "FlowLayout", &mut problems) },
            btnZona: Button { id: handles::resolve(ui, root, "btnZona", "Button", &mut problems) },
            btnApagarZonas: Button { id: handles::resolve(ui, root, "btnApagarZonas", "Button", &mut problems) },
            lblZonasDica: Label { id: handles::resolve(ui, root, "lblZonasDica", "Label", &mut problems) },
            tabAlertas: TabItem { id: handles::resolve(ui, root, "tabAlertas", "TabItem", &mut problems) },
            imgAlerta: Image { id: handles::resolve(ui, root, "imgAlerta", "Image", &mut problems) },
            pnlAlertasBotoes: Panel { id: handles::resolve(ui, root, "pnlAlertasBotoes", "Panel", &mut problems) },
            btnAbrirEventos: Button { id: handles::resolve(ui, root, "btnAbrirEventos", "Button", &mut problems) },
            btnApagarAlertas: Button { id: handles::resolve(ui, root, "btnApagarAlertas", "Button", &mut problems) },
            lstAlertas: ListBox { id: handles::resolve(ui, root, "lstAlertas", "ListBox", &mut problems) },
            tabPtz: TabItem { id: handles::resolve(ui, root, "tabPtz", "TabItem", &mut problems) },
            pnlPtz: Panel { id: handles::resolve(ui, root, "pnlPtz", "Panel", &mut problems) },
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
            pnlAoVivo: FlowLayout { id: handles::resolve(ui, root, "pnlAoVivo", "FlowLayout", &mut problems) },
            lblImagem: Label { id: handles::resolve(ui, root, "lblImagem", "Label", &mut problems) },
            cmbQualidade: ComboBox { id: handles::resolve(ui, root, "cmbQualidade", "ComboBox", &mut problems) },
            btnFotoVideo: Button { id: handles::resolve(ui, root, "btnFotoVideo", "Button", &mut problems) },
            lblNoAr: Label { id: handles::resolve(ui, root, "lblNoAr", "Label", &mut problems) },
            estVazio: EmptyState { id: handles::resolve(ui, root, "estVazio", "EmptyState", &mut problems) },
            pnlVideo: Panel { id: handles::resolve(ui, root, "pnlVideo", "Panel", &mut problems) },
            vidCamera: VideoPlayer { id: handles::resolve(ui, root, "vidCamera", "VideoPlayer", &mut problems) },
            imgFoto: Image { id: handles::resolve(ui, root, "imgFoto", "Image", &mut problems) },
            tmrDeteccao: Timer { id: handles::resolve(ui, root, "tmrDeteccao", "Timer", &mut problems) },
            ntfAlerta: Notification { id: handles::resolve(ui, root, "ntfAlerta", "Notification", &mut problems) },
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
            pnlBotoesVideo: instance.pnlBotoesVideo,
            btnAoVivo: instance.btnAoVivo,
            btnTestar: instance.btnTestar,
            pnlLateral: instance.pnlLateral,
            tabLateral: instance.tabLateral,
            tabDiagnostico: instance.tabDiagnostico,
            memDiagnostico: instance.memDiagnostico,
            tabDeteccao: instance.tabDeteccao,
            scrDeteccao: instance.scrDeteccao,
            chkDetectar: instance.chkDetectar,
            lblDetStatus: instance.lblDetStatus,
            lblClasses: instance.lblClasses,
            pnlClasses: instance.pnlClasses,
            chkPessoas: instance.chkPessoas,
            chkVeiculos: instance.chkVeiculos,
            chkAnimais: instance.chkAnimais,
            chkOutros: instance.chkOutros,
            lblConfianca: instance.lblConfianca,
            trkConfianca: instance.trkConfianca,
            lblZonas: instance.lblZonas,
            pnlZonas: instance.pnlZonas,
            btnZona: instance.btnZona,
            btnApagarZonas: instance.btnApagarZonas,
            lblZonasDica: instance.lblZonasDica,
            tabAlertas: instance.tabAlertas,
            imgAlerta: instance.imgAlerta,
            pnlAlertasBotoes: instance.pnlAlertasBotoes,
            btnAbrirEventos: instance.btnAbrirEventos,
            btnApagarAlertas: instance.btnApagarAlertas,
            lstAlertas: instance.lstAlertas,
            tabPtz: instance.tabPtz,
            pnlPtz: instance.pnlPtz,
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
            pnlAoVivo: instance.pnlAoVivo,
            lblImagem: instance.lblImagem,
            cmbQualidade: instance.cmbQualidade,
            btnFotoVideo: instance.btnFotoVideo,
            lblNoAr: instance.lblNoAr,
            estVazio: instance.estVazio,
            pnlVideo: instance.pnlVideo,
            vidCamera: instance.vidCamera,
            imgFoto: instance.imgFoto,
            tmrDeteccao: instance.tmrDeteccao,
            ntfAlerta: instance.ntfAlerta,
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
            "btnAoVivo" => Some(self.btnAoVivo),
            "btnTestar" => Some(self.btnTestar),
            "btnZona" => Some(self.btnZona),
            "btnApagarZonas" => Some(self.btnApagarZonas),
            "btnAbrirEventos" => Some(self.btnAbrirEventos),
            "btnApagarAlertas" => Some(self.btnApagarAlertas),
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
            "btnFotoVideo" => Some(self.btnFotoVideo),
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
            "chkDetectar" => Some(self.chkDetectar),
            "chkPessoas" => Some(self.chkPessoas),
            "chkVeiculos" => Some(self.chkVeiculos),
            "chkAnimais" => Some(self.chkAnimais),
            "chkOutros" => Some(self.chkOutros),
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
            "cmbQualidade" => Some(self.cmbQualidade),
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
            "pnlClasses" => Some(self.pnlClasses),
            "pnlZonas" => Some(self.pnlZonas),
            "pnlHttp" => Some(self.pnlHttp),
            "pnlZoom" => Some(self.pnlZoom),
            "pnlAoVivo" => Some(self.pnlAoVivo),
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
            "imgAlerta" => Some(self.imgAlerta),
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
            "lblDetStatus" => Some(self.lblDetStatus),
            "lblClasses" => Some(self.lblClasses),
            "lblConfianca" => Some(self.lblConfianca),
            "lblZonas" => Some(self.lblZonas),
            "lblZonasDica" => Some(self.lblZonasDica),
            "lblPtzEstado" => Some(self.lblPtzEstado),
            "lblHttp" => Some(self.lblHttp),
            "lblZoom" => Some(self.lblZoom),
            "lblPan" => Some(self.lblPan),
            "lblImagem" => Some(self.lblImagem),
            "lblNoAr" => Some(self.lblNoAr),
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
            "lstAlertas" => Some(self.lstAlertas),
            _ => None,
        }
    }

    /// O ListBox que disparou o evento (`None` se o `sender` não é um ListBox deste form).
    pub fn sender_as_list_box(&self, ui: &Ui, sender: ComponentId) -> Option<ListBox> {
        self.find_list_box(ui.name(sender)?)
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

    /// O Notification deste form com o nome (`None` se não há um Notification com ele).
    pub fn find_notification(&self, name: &str) -> Option<Notification> {
        match name {
            "ntfAlerta" => Some(self.ntfAlerta),
            _ => None,
        }
    }

    /// O Notification que disparou o evento (`None` se o `sender` não é um Notification deste form).
    pub fn sender_as_notification(&self, ui: &Ui, sender: ComponentId) -> Option<Notification> {
        self.find_notification(ui.name(sender)?)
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
            "pnlBotoesVideo" => Some(self.pnlBotoesVideo),
            "pnlLateral" => Some(self.pnlLateral),
            "pnlAlertasBotoes" => Some(self.pnlAlertasBotoes),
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

    /// O ScrollBox deste form com o nome (`None` se não há um ScrollBox com ele).
    pub fn find_scroll_box(&self, name: &str) -> Option<ScrollBox> {
        match name {
            "scrDeteccao" => Some(self.scrDeteccao),
            _ => None,
        }
    }

    /// O ScrollBox que disparou o evento (`None` se o `sender` não é um ScrollBox deste form).
    pub fn sender_as_scroll_box(&self, ui: &Ui, sender: ComponentId) -> Option<ScrollBox> {
        self.find_scroll_box(ui.name(sender)?)
    }

    /// O TabControl deste form com o nome (`None` se não há um TabControl com ele).
    pub fn find_tab_control(&self, name: &str) -> Option<TabControl> {
        match name {
            "tabLateral" => Some(self.tabLateral),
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
            "tabDiagnostico" => Some(self.tabDiagnostico),
            "tabDeteccao" => Some(self.tabDeteccao),
            "tabAlertas" => Some(self.tabAlertas),
            "tabPtz" => Some(self.tabPtz),
            _ => None,
        }
    }

    /// O TabItem que disparou o evento (`None` se o `sender` não é um TabItem deste form).
    pub fn sender_as_tab_item(&self, ui: &Ui, sender: ComponentId) -> Option<TabItem> {
        self.find_tab_item(ui.name(sender)?)
    }

    /// O Timer deste form com o nome (`None` se não há um Timer com ele).
    pub fn find_timer(&self, name: &str) -> Option<Timer> {
        match name {
            "tmrVigia" => Some(self.tmrVigia),
            "tmrAoVivo" => Some(self.tmrAoVivo),
            "tmrDeteccao" => Some(self.tmrDeteccao),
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
            "trkConfianca" => Some(self.trkConfianca),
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
