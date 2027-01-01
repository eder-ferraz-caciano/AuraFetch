
/// O form frmHttp: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmHttp {
    pub form: Form,
    pub tmrWs: Timer,
    pub dlgImportar: OpenDialog,
    pub dlgExportar: SaveDialog,
    pub tmrGravar: Timer,
    pub clpArea: Clipboard,
    pub dlgArquivo: OpenDialog,
    pub dlgSalvarResposta: SaveDialog,
    pub pnlColecao: Panel,
    pub pnlAcoesColecao: FlowLayout,
    pub btnNovaRequisicao: Button,
    pub btnNovaPasta: Button,
    pub btnDuplicar: Button,
    pub btnExcluir: Button,
    pub btnMenuItem: Button,
    pub btnColarCurl: Button,
    pub btnImportar: Button,
    pub btnExportar: Button,
    pub btnTemplateCrud: Button,
    pub pnlAmbiente: Panel,
    pub cmbAmbiente: ComboBox,
    pub edtBusca: Edit,
    pub pnlRenomear: Panel,
    pub edtRenomear: Edit,
    pub lblColecaoAviso: Label,
    pub trvColecao: TreeView,
    pub edtQaCaminho: Edit,
    pub splColecao: Splitter,
    pub pnlEditor: Panel,
    pub pnlConfirma: Panel,
    pub lblConfirma: Label,
    pub btnConfirmaNao: Button,
    pub btnConfirmaSim: Button,
    pub pnlCurl: Panel,
    pub pnlCurlTopo: Panel,
    pub lblCurl: Label,
    pub btnCurlFechar: Button,
    pub btnCurlCriar: Button,
    pub memCurl: CodeEditor,
    pub pnlNome: Panel,
    pub cmbAmbienteReq: ComboBox,
    pub edtNome: Edit,
    pub estVazio: EmptyState,
    pub pnlRequisicao: Panel,
    pub pnlFaixaProd: Panel,
    pub lblFaixaProd: Label,
    pub pnlUrl: Panel,
    pub cmbMetodo: ComboBox,
    pub edtUrl: Edit,
    pub btnEnviar: Button,
    pub lblAviso: Label,
    pub tabRequisicao: TabControl,
    pub tabParams: TabItem,
    pub memParams: CodeEditor,
    pub tabHeaders: TabItem,
    pub memHeaders: CodeEditor,
    pub tabAuth: TabItem,
    pub pnlAuth: FlowLayout,
    pub cmbAuth: ComboBox,
    pub cmbApiKeyOnde: ComboBox,
    pub pnlAuth1: Panel,
    pub lblAuth1: Label,
    pub edtAuth1: Edit,
    pub pnlAuth2: Panel,
    pub lblAuth2: Label,
    pub edtAuth2: Edit,
    pub pnlOAuth2: Panel,
    pub pnlOAuthUrl: Panel,
    pub edtOAuthUrl: Edit,
    pub btnObterToken: Button,
    pub grdOAuth: GridLayout,
    pub edtOAuthId: Edit,
    pub edtOAuthSegredo: Edit,
    pub edtOAuthEscopo: Edit,
    pub lblAuthHerdada: Label,
    pub tabBody: TabItem,
    pub pnlCorpoTipo: Panel,
    pub cmbCorpo: ComboBox,
    pub edtArquivo: Edit,
    pub btnArquivo: Button,
    pub pnlGraphqlVars: Panel,
    pub lblGraphqlVars: Label,
    pub memGraphqlVariaveis: CodeEditor,
    pub memCorpo: CodeEditor,
    pub tabTestes: TabItem,
    pub lblTestes: Label,
    pub memTestes: CodeEditor,
    pub tabScripts: TabItem,
    pub pnlScriptsTopo: FlowLayout,
    pub cmbExemplo: ComboBox,
    pub btnLigarScripts: Button,
    pub lblScriptsAviso: Label,
    pub tabScriptsFase: TabControl,
    pub tabPre: TabItem,
    pub memPre: CodeEditor,
    pub tabPos: TabItem,
    pub memPos: CodeEditor,
    pub tabOpcoes: TabItem,
    pub pnlTimeout: Panel,
    pub lblTimeout: Label,
    pub nbxTimeout: NumberBox,
    pub pnlRedirecionar: FlowLayout,
    pub chkRedirecionar: CheckBox,
    pub lblMaxRedir: Label,
    pub nbxMaxRedir: NumberBox,
    pub pnlOpcoesCaixas: FlowLayout,
    pub chkTlsInseguro: CheckBox,
    pub chkCookies: CheckBox,
    pub pnlProxy: Panel,
    pub lblProxy: Label,
    pub edtProxy: Edit,
    pub pnlRepetir: FlowLayout,
    pub lblRepetir: Label,
    pub nbxIntervalo: NumberBox,
    pub btnRepetir: Button,
    pub splResposta: Splitter,
    pub pnlResposta: Panel,
    pub pnlStatus: Panel,
    pub lblStatus: Label,
    pub btnSalvarResposta: Button,
    pub btnCopiarResposta: Button,
    pub btnVirarTeste: Button,
    pub btnBaixar: Button,
    pub btnAbrirResposta: Button,
    pub cmbVisao: ComboBox,
    pub tabResposta: TabControl,
    pub tabCorpoResposta: TabItem,
    pub estResposta: EmptyState,
    pub memResposta: CodeEditor,
    pub imgResposta: Image,
    pub tabHeadersResposta: TabItem,
    pub memHeadersResposta: Memo,
    pub tabConsole: TabItem,
    pub pnlConsoleTopo: Panel,
    pub lblConsole: Label,
    pub btnLimparConsole: Button,
    pub btnCopiarConsole: Button,
    pub memConsole: Memo,
    pub tabCodigo: TabItem,
    pub pnlCodigoTopo: Panel,
    pub cmbCodigo: ComboBox,
    pub lblCodigo: Label,
    pub btnCopiarCodigo: Button,
    pub memCodigoGerado: CodeEditor,
    pub pnlWs: Panel,
    pub edtWsMensagem: Edit,
    pub btnWsLimpar: Button,
    pub btnWsEnviar: Button,
    pub pnlPasta: Panel,
    pub pnlPastaAmbiente: FlowLayout,
    pub lblPastaAmbiente: Label,
    pub cmbAmbientePasta: ComboBox,
    pub tabPasta: TabControl,
    pub tabAuthPasta: TabItem,
    pub pnlAuthPastaTipo: FlowLayout,
    pub cmbAuthPasta: ComboBox,
    pub cmbApiKeyOndePasta: ComboBox,
    pub pnlAuthPasta1: Panel,
    pub lblAuthPasta1: Label,
    pub edtAuthPasta1: Edit,
    pub pnlAuthPasta2: Panel,
    pub lblAuthPasta2: Label,
    pub edtAuthPasta2: Edit,
    pub lblAuthPastaDica: Label,
    pub tabHeadersPasta: TabItem,
    pub memHeadersPasta: CodeEditor,
    pub tabVariaveisPasta: TabItem,
    pub pnlVarPastaTopo: FlowLayout,
    pub lblVarPastaAmbiente: Label,
    pub cmbVarPastaAmbiente: ComboBox,
    pub pnlVarPastaAcoes: FlowLayout,
    pub btnNovaVarPasta: Button,
    pub btnExcluirVarPasta: Button,
    pub chkVarTextoPasta: CheckBox,
    pub lblVarDicaPasta: Label,
    pub grdVarPasta: DataGrid,
    pub memVariaveisPasta: CodeEditor,
    pub tabScriptsPasta: TabItem,
    pub pnlScriptsTopoPasta: FlowLayout,
    pub cmbExemploPasta: ComboBox,
    pub btnLigarScriptsPasta: Button,
    pub lblScriptsAvisoPasta: Label,
    pub tabScriptsFasePasta: TabControl,
    pub tabPrePasta: TabItem,
    pub memPrePasta: CodeEditor,
    pub tabPosPasta: TabItem,
    pub memPosPasta: CodeEditor,
    pub tabRunnerPasta: TabItem,
    pub pnlRunner: Panel,
    pub pnlRunnerTopo: Panel,
    pub btnRodarRunner: Button,
    pub btnRelatorio: Button,
    pub cmbRunnerPasso: ComboBox,
    pub lblRunner: Label,
    pub lblRunnerAviso: Label,
    pub memRelatorio: CodeEditor,
    pub memRunner: CodeEditor,
    pub pnlWorkspace: Panel,
    pub tabWorkspace: TabControl,
    pub tabAmbientes: TabItem,
    pub pnlAmbientesTopo: FlowLayout,
    pub cmbAmbienteEditar: ComboBox,
    pub edtNomeAmbiente: Edit,
    pub btnNovoAmbiente: Button,
    pub btnExcluirAmbiente: Button,
    pub chkProducao: CheckBox,
    pub pnlVarAmbienteAcoes: FlowLayout,
    pub btnNovaVarAmbiente: Button,
    pub btnExcluirVarAmbiente: Button,
    pub chkVarTextoAmbiente: CheckBox,
    pub lblVarDicaAmbiente: Label,
    pub grdVarAmbiente: DataGrid,
    pub memVariaveisAmbiente: CodeEditor,
    pub tabGlobais: TabItem,
    pub pnlVarGlobaisAcoes: FlowLayout,
    pub btnNovaVarGlobais: Button,
    pub btnExcluirVarGlobais: Button,
    pub chkVarTextoGlobais: CheckBox,
    pub lblVarDicaGlobais: Label,
    pub grdVarGlobais: DataGrid,
    pub memGlobais: CodeEditor,
    pub tabHistorico: TabItem,
    pub pnlHistoricoTopo: Panel,
    pub lblHistorico: Label,
    pub btnLimparHistorico: Button,
    pub lstHistorico: ListBox,
    pub tabCookies: TabItem,
    pub pnlCookiesTopo: Panel,
    pub lblCookies: Label,
    pub btnLimparCookies: Button,
    pub memCookies: Memo,
    pub tabRunnerWorkspace: TabItem,
    pub tabResumo: TabItem,
    pub pnlResumo: FlowLayout,
    pub pnlResumoRaiz: Panel,
    pub lblResumoRaizTitulo: Label,
    pub lblResumoRaiz: Label,
    pub pnlResumoPastas: Panel,
    pub lblResumoPastasTitulo: Label,
    pub lblResumoPastas: Label,
    pub pnlResumoRequisicoes: Panel,
    pub lblResumoRequisicoesTitulo: Label,
    pub lblResumoRequisicoes: Label,
    pub pnlResumoAmbientes: Panel,
    pub lblResumoAmbientesTitulo: Label,
    pub lblResumoAmbientes: Label,
    pub pnlResumoHistorico: Panel,
    pub lblResumoHistoricoTitulo: Label,
    pub lblResumoHistorico: Label,
    pub lblResumoAmbiente: Label,
    pub tabAssistente: TabItem,
    pub chkMcp: CheckBox,
    pub lblMcpInfo: Label,
    pub lblMcpRegistroTitulo: Label,
    pub memMcpRegistro: Memo,
    pub tmrRunner: Timer,
    pub dlgRelatorio: SaveDialog,
    pub dlgBaixar: SaveDialog,
    pub tmrBaixar: Timer,
    pub tmrRepetir: Timer,
    pub mnuItem: PopupMenu,
    pub mniRenomear: MenuItem,
    pub mniDuplicar: MenuItem,
    pub mniCopiarCurl: MenuItem,
    pub mniSep1: MenuItem,
    pub mniMoverCima: MenuItem,
    pub mniMoverBaixo: MenuItem,
    pub mniMoverFora: MenuItem,
    pub mniSep2: MenuItem,
    pub mniExcluir: MenuItem,
    pub cdsVarGlobais: ClientDataSet,
    pub cdsVarGlobaisId: Field,
    pub cdsVarGlobaisChave: Field,
    pub cdsVarGlobaisValor: Field,
    pub cdsVarGlobaisDescricao: Field,
    pub cdsVarGlobaisSecreto: Field,
    pub dsVarGlobais: DataSource,
    pub cdsVarAmbiente: ClientDataSet,
    pub cdsVarAmbienteId: Field,
    pub cdsVarAmbienteChave: Field,
    pub cdsVarAmbienteValor: Field,
    pub cdsVarAmbienteDescricao: Field,
    pub cdsVarAmbienteSecreto: Field,
    pub dsVarAmbiente: DataSource,
    pub cdsVarPasta: ClientDataSet,
    pub cdsVarPastaId: Field,
    pub cdsVarPastaChave: Field,
    pub cdsVarPastaValor: Field,
    pub cdsVarPastaDescricao: Field,
    pub cdsVarPastaSecreto: Field,
    pub dsVarPasta: DataSource,
    pub tmrMcp: Timer,
    pub data: super::http_http::Data,
}

/// Os componentes do frmHttp sem o estado, para o código fora dos handlers
/// (`FrmHttp::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmHttpComponents {
    pub form: Form,
    pub tmrWs: Timer,
    pub dlgImportar: OpenDialog,
    pub dlgExportar: SaveDialog,
    pub tmrGravar: Timer,
    pub clpArea: Clipboard,
    pub dlgArquivo: OpenDialog,
    pub dlgSalvarResposta: SaveDialog,
    pub pnlColecao: Panel,
    pub pnlAcoesColecao: FlowLayout,
    pub btnNovaRequisicao: Button,
    pub btnNovaPasta: Button,
    pub btnDuplicar: Button,
    pub btnExcluir: Button,
    pub btnMenuItem: Button,
    pub btnColarCurl: Button,
    pub btnImportar: Button,
    pub btnExportar: Button,
    pub btnTemplateCrud: Button,
    pub pnlAmbiente: Panel,
    pub cmbAmbiente: ComboBox,
    pub edtBusca: Edit,
    pub pnlRenomear: Panel,
    pub edtRenomear: Edit,
    pub lblColecaoAviso: Label,
    pub trvColecao: TreeView,
    pub edtQaCaminho: Edit,
    pub splColecao: Splitter,
    pub pnlEditor: Panel,
    pub pnlConfirma: Panel,
    pub lblConfirma: Label,
    pub btnConfirmaNao: Button,
    pub btnConfirmaSim: Button,
    pub pnlCurl: Panel,
    pub pnlCurlTopo: Panel,
    pub lblCurl: Label,
    pub btnCurlFechar: Button,
    pub btnCurlCriar: Button,
    pub memCurl: CodeEditor,
    pub pnlNome: Panel,
    pub cmbAmbienteReq: ComboBox,
    pub edtNome: Edit,
    pub estVazio: EmptyState,
    pub pnlRequisicao: Panel,
    pub pnlFaixaProd: Panel,
    pub lblFaixaProd: Label,
    pub pnlUrl: Panel,
    pub cmbMetodo: ComboBox,
    pub edtUrl: Edit,
    pub btnEnviar: Button,
    pub lblAviso: Label,
    pub tabRequisicao: TabControl,
    pub tabParams: TabItem,
    pub memParams: CodeEditor,
    pub tabHeaders: TabItem,
    pub memHeaders: CodeEditor,
    pub tabAuth: TabItem,
    pub pnlAuth: FlowLayout,
    pub cmbAuth: ComboBox,
    pub cmbApiKeyOnde: ComboBox,
    pub pnlAuth1: Panel,
    pub lblAuth1: Label,
    pub edtAuth1: Edit,
    pub pnlAuth2: Panel,
    pub lblAuth2: Label,
    pub edtAuth2: Edit,
    pub pnlOAuth2: Panel,
    pub pnlOAuthUrl: Panel,
    pub edtOAuthUrl: Edit,
    pub btnObterToken: Button,
    pub grdOAuth: GridLayout,
    pub edtOAuthId: Edit,
    pub edtOAuthSegredo: Edit,
    pub edtOAuthEscopo: Edit,
    pub lblAuthHerdada: Label,
    pub tabBody: TabItem,
    pub pnlCorpoTipo: Panel,
    pub cmbCorpo: ComboBox,
    pub edtArquivo: Edit,
    pub btnArquivo: Button,
    pub pnlGraphqlVars: Panel,
    pub lblGraphqlVars: Label,
    pub memGraphqlVariaveis: CodeEditor,
    pub memCorpo: CodeEditor,
    pub tabTestes: TabItem,
    pub lblTestes: Label,
    pub memTestes: CodeEditor,
    pub tabScripts: TabItem,
    pub pnlScriptsTopo: FlowLayout,
    pub cmbExemplo: ComboBox,
    pub btnLigarScripts: Button,
    pub lblScriptsAviso: Label,
    pub tabScriptsFase: TabControl,
    pub tabPre: TabItem,
    pub memPre: CodeEditor,
    pub tabPos: TabItem,
    pub memPos: CodeEditor,
    pub tabOpcoes: TabItem,
    pub pnlTimeout: Panel,
    pub lblTimeout: Label,
    pub nbxTimeout: NumberBox,
    pub pnlRedirecionar: FlowLayout,
    pub chkRedirecionar: CheckBox,
    pub lblMaxRedir: Label,
    pub nbxMaxRedir: NumberBox,
    pub pnlOpcoesCaixas: FlowLayout,
    pub chkTlsInseguro: CheckBox,
    pub chkCookies: CheckBox,
    pub pnlProxy: Panel,
    pub lblProxy: Label,
    pub edtProxy: Edit,
    pub pnlRepetir: FlowLayout,
    pub lblRepetir: Label,
    pub nbxIntervalo: NumberBox,
    pub btnRepetir: Button,
    pub splResposta: Splitter,
    pub pnlResposta: Panel,
    pub pnlStatus: Panel,
    pub lblStatus: Label,
    pub btnSalvarResposta: Button,
    pub btnCopiarResposta: Button,
    pub btnVirarTeste: Button,
    pub btnBaixar: Button,
    pub btnAbrirResposta: Button,
    pub cmbVisao: ComboBox,
    pub tabResposta: TabControl,
    pub tabCorpoResposta: TabItem,
    pub estResposta: EmptyState,
    pub memResposta: CodeEditor,
    pub imgResposta: Image,
    pub tabHeadersResposta: TabItem,
    pub memHeadersResposta: Memo,
    pub tabConsole: TabItem,
    pub pnlConsoleTopo: Panel,
    pub lblConsole: Label,
    pub btnLimparConsole: Button,
    pub btnCopiarConsole: Button,
    pub memConsole: Memo,
    pub tabCodigo: TabItem,
    pub pnlCodigoTopo: Panel,
    pub cmbCodigo: ComboBox,
    pub lblCodigo: Label,
    pub btnCopiarCodigo: Button,
    pub memCodigoGerado: CodeEditor,
    pub pnlWs: Panel,
    pub edtWsMensagem: Edit,
    pub btnWsLimpar: Button,
    pub btnWsEnviar: Button,
    pub pnlPasta: Panel,
    pub pnlPastaAmbiente: FlowLayout,
    pub lblPastaAmbiente: Label,
    pub cmbAmbientePasta: ComboBox,
    pub tabPasta: TabControl,
    pub tabAuthPasta: TabItem,
    pub pnlAuthPastaTipo: FlowLayout,
    pub cmbAuthPasta: ComboBox,
    pub cmbApiKeyOndePasta: ComboBox,
    pub pnlAuthPasta1: Panel,
    pub lblAuthPasta1: Label,
    pub edtAuthPasta1: Edit,
    pub pnlAuthPasta2: Panel,
    pub lblAuthPasta2: Label,
    pub edtAuthPasta2: Edit,
    pub lblAuthPastaDica: Label,
    pub tabHeadersPasta: TabItem,
    pub memHeadersPasta: CodeEditor,
    pub tabVariaveisPasta: TabItem,
    pub pnlVarPastaTopo: FlowLayout,
    pub lblVarPastaAmbiente: Label,
    pub cmbVarPastaAmbiente: ComboBox,
    pub pnlVarPastaAcoes: FlowLayout,
    pub btnNovaVarPasta: Button,
    pub btnExcluirVarPasta: Button,
    pub chkVarTextoPasta: CheckBox,
    pub lblVarDicaPasta: Label,
    pub grdVarPasta: DataGrid,
    pub memVariaveisPasta: CodeEditor,
    pub tabScriptsPasta: TabItem,
    pub pnlScriptsTopoPasta: FlowLayout,
    pub cmbExemploPasta: ComboBox,
    pub btnLigarScriptsPasta: Button,
    pub lblScriptsAvisoPasta: Label,
    pub tabScriptsFasePasta: TabControl,
    pub tabPrePasta: TabItem,
    pub memPrePasta: CodeEditor,
    pub tabPosPasta: TabItem,
    pub memPosPasta: CodeEditor,
    pub tabRunnerPasta: TabItem,
    pub pnlRunner: Panel,
    pub pnlRunnerTopo: Panel,
    pub btnRodarRunner: Button,
    pub btnRelatorio: Button,
    pub cmbRunnerPasso: ComboBox,
    pub lblRunner: Label,
    pub lblRunnerAviso: Label,
    pub memRelatorio: CodeEditor,
    pub memRunner: CodeEditor,
    pub pnlWorkspace: Panel,
    pub tabWorkspace: TabControl,
    pub tabAmbientes: TabItem,
    pub pnlAmbientesTopo: FlowLayout,
    pub cmbAmbienteEditar: ComboBox,
    pub edtNomeAmbiente: Edit,
    pub btnNovoAmbiente: Button,
    pub btnExcluirAmbiente: Button,
    pub chkProducao: CheckBox,
    pub pnlVarAmbienteAcoes: FlowLayout,
    pub btnNovaVarAmbiente: Button,
    pub btnExcluirVarAmbiente: Button,
    pub chkVarTextoAmbiente: CheckBox,
    pub lblVarDicaAmbiente: Label,
    pub grdVarAmbiente: DataGrid,
    pub memVariaveisAmbiente: CodeEditor,
    pub tabGlobais: TabItem,
    pub pnlVarGlobaisAcoes: FlowLayout,
    pub btnNovaVarGlobais: Button,
    pub btnExcluirVarGlobais: Button,
    pub chkVarTextoGlobais: CheckBox,
    pub lblVarDicaGlobais: Label,
    pub grdVarGlobais: DataGrid,
    pub memGlobais: CodeEditor,
    pub tabHistorico: TabItem,
    pub pnlHistoricoTopo: Panel,
    pub lblHistorico: Label,
    pub btnLimparHistorico: Button,
    pub lstHistorico: ListBox,
    pub tabCookies: TabItem,
    pub pnlCookiesTopo: Panel,
    pub lblCookies: Label,
    pub btnLimparCookies: Button,
    pub memCookies: Memo,
    pub tabRunnerWorkspace: TabItem,
    pub tabResumo: TabItem,
    pub pnlResumo: FlowLayout,
    pub pnlResumoRaiz: Panel,
    pub lblResumoRaizTitulo: Label,
    pub lblResumoRaiz: Label,
    pub pnlResumoPastas: Panel,
    pub lblResumoPastasTitulo: Label,
    pub lblResumoPastas: Label,
    pub pnlResumoRequisicoes: Panel,
    pub lblResumoRequisicoesTitulo: Label,
    pub lblResumoRequisicoes: Label,
    pub pnlResumoAmbientes: Panel,
    pub lblResumoAmbientesTitulo: Label,
    pub lblResumoAmbientes: Label,
    pub pnlResumoHistorico: Panel,
    pub lblResumoHistoricoTitulo: Label,
    pub lblResumoHistorico: Label,
    pub lblResumoAmbiente: Label,
    pub tabAssistente: TabItem,
    pub chkMcp: CheckBox,
    pub lblMcpInfo: Label,
    pub lblMcpRegistroTitulo: Label,
    pub memMcpRegistro: Memo,
    pub tmrRunner: Timer,
    pub dlgRelatorio: SaveDialog,
    pub dlgBaixar: SaveDialog,
    pub tmrBaixar: Timer,
    pub tmrRepetir: Timer,
    pub mnuItem: PopupMenu,
    pub mniRenomear: MenuItem,
    pub mniDuplicar: MenuItem,
    pub mniCopiarCurl: MenuItem,
    pub mniSep1: MenuItem,
    pub mniMoverCima: MenuItem,
    pub mniMoverBaixo: MenuItem,
    pub mniMoverFora: MenuItem,
    pub mniSep2: MenuItem,
    pub mniExcluir: MenuItem,
    pub cdsVarGlobais: ClientDataSet,
    pub cdsVarGlobaisId: Field,
    pub cdsVarGlobaisChave: Field,
    pub cdsVarGlobaisValor: Field,
    pub cdsVarGlobaisDescricao: Field,
    pub cdsVarGlobaisSecreto: Field,
    pub dsVarGlobais: DataSource,
    pub cdsVarAmbiente: ClientDataSet,
    pub cdsVarAmbienteId: Field,
    pub cdsVarAmbienteChave: Field,
    pub cdsVarAmbienteValor: Field,
    pub cdsVarAmbienteDescricao: Field,
    pub cdsVarAmbienteSecreto: Field,
    pub dsVarAmbiente: DataSource,
    pub cdsVarPasta: ClientDataSet,
    pub cdsVarPastaId: Field,
    pub cdsVarPastaChave: Field,
    pub cdsVarPastaValor: Field,
    pub cdsVarPastaDescricao: Field,
    pub cdsVarPastaSecreto: Field,
    pub dsVarPasta: DataSource,
    pub tmrMcp: Timer,
}

impl std::ops::Deref for FrmHttp {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmHttp {
    /// Monta a instância de um frmHttp recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            tmrWs: Timer { id: handles::resolve(ui, root, "tmrWs", "Timer", &mut problems) },
            dlgImportar: OpenDialog { id: handles::resolve(ui, root, "dlgImportar", "OpenDialog", &mut problems) },
            dlgExportar: SaveDialog { id: handles::resolve(ui, root, "dlgExportar", "SaveDialog", &mut problems) },
            tmrGravar: Timer { id: handles::resolve(ui, root, "tmrGravar", "Timer", &mut problems) },
            clpArea: Clipboard { id: handles::resolve(ui, root, "clpArea", "Clipboard", &mut problems) },
            dlgArquivo: OpenDialog { id: handles::resolve(ui, root, "dlgArquivo", "OpenDialog", &mut problems) },
            dlgSalvarResposta: SaveDialog { id: handles::resolve(ui, root, "dlgSalvarResposta", "SaveDialog", &mut problems) },
            pnlColecao: Panel { id: handles::resolve(ui, root, "pnlColecao", "Panel", &mut problems) },
            pnlAcoesColecao: FlowLayout { id: handles::resolve(ui, root, "pnlAcoesColecao", "FlowLayout", &mut problems) },
            btnNovaRequisicao: Button { id: handles::resolve(ui, root, "btnNovaRequisicao", "Button", &mut problems) },
            btnNovaPasta: Button { id: handles::resolve(ui, root, "btnNovaPasta", "Button", &mut problems) },
            btnDuplicar: Button { id: handles::resolve(ui, root, "btnDuplicar", "Button", &mut problems) },
            btnExcluir: Button { id: handles::resolve(ui, root, "btnExcluir", "Button", &mut problems) },
            btnMenuItem: Button { id: handles::resolve(ui, root, "btnMenuItem", "Button", &mut problems) },
            btnColarCurl: Button { id: handles::resolve(ui, root, "btnColarCurl", "Button", &mut problems) },
            btnImportar: Button { id: handles::resolve(ui, root, "btnImportar", "Button", &mut problems) },
            btnExportar: Button { id: handles::resolve(ui, root, "btnExportar", "Button", &mut problems) },
            btnTemplateCrud: Button { id: handles::resolve(ui, root, "btnTemplateCrud", "Button", &mut problems) },
            pnlAmbiente: Panel { id: handles::resolve(ui, root, "pnlAmbiente", "Panel", &mut problems) },
            cmbAmbiente: ComboBox { id: handles::resolve(ui, root, "cmbAmbiente", "ComboBox", &mut problems) },
            edtBusca: Edit { id: handles::resolve(ui, root, "edtBusca", "Edit", &mut problems) },
            pnlRenomear: Panel { id: handles::resolve(ui, root, "pnlRenomear", "Panel", &mut problems) },
            edtRenomear: Edit { id: handles::resolve(ui, root, "edtRenomear", "Edit", &mut problems) },
            lblColecaoAviso: Label { id: handles::resolve(ui, root, "lblColecaoAviso", "Label", &mut problems) },
            trvColecao: TreeView { id: handles::resolve(ui, root, "trvColecao", "TreeView", &mut problems) },
            edtQaCaminho: Edit { id: handles::resolve(ui, root, "edtQaCaminho", "Edit", &mut problems) },
            splColecao: Splitter { id: handles::resolve(ui, root, "splColecao", "Splitter", &mut problems) },
            pnlEditor: Panel { id: handles::resolve(ui, root, "pnlEditor", "Panel", &mut problems) },
            pnlConfirma: Panel { id: handles::resolve(ui, root, "pnlConfirma", "Panel", &mut problems) },
            lblConfirma: Label { id: handles::resolve(ui, root, "lblConfirma", "Label", &mut problems) },
            btnConfirmaNao: Button { id: handles::resolve(ui, root, "btnConfirmaNao", "Button", &mut problems) },
            btnConfirmaSim: Button { id: handles::resolve(ui, root, "btnConfirmaSim", "Button", &mut problems) },
            pnlCurl: Panel { id: handles::resolve(ui, root, "pnlCurl", "Panel", &mut problems) },
            pnlCurlTopo: Panel { id: handles::resolve(ui, root, "pnlCurlTopo", "Panel", &mut problems) },
            lblCurl: Label { id: handles::resolve(ui, root, "lblCurl", "Label", &mut problems) },
            btnCurlFechar: Button { id: handles::resolve(ui, root, "btnCurlFechar", "Button", &mut problems) },
            btnCurlCriar: Button { id: handles::resolve(ui, root, "btnCurlCriar", "Button", &mut problems) },
            memCurl: CodeEditor { id: handles::resolve(ui, root, "memCurl", "CodeEditor", &mut problems) },
            pnlNome: Panel { id: handles::resolve(ui, root, "pnlNome", "Panel", &mut problems) },
            cmbAmbienteReq: ComboBox { id: handles::resolve(ui, root, "cmbAmbienteReq", "ComboBox", &mut problems) },
            edtNome: Edit { id: handles::resolve(ui, root, "edtNome", "Edit", &mut problems) },
            estVazio: EmptyState { id: handles::resolve(ui, root, "estVazio", "EmptyState", &mut problems) },
            pnlRequisicao: Panel { id: handles::resolve(ui, root, "pnlRequisicao", "Panel", &mut problems) },
            pnlFaixaProd: Panel { id: handles::resolve(ui, root, "pnlFaixaProd", "Panel", &mut problems) },
            lblFaixaProd: Label { id: handles::resolve(ui, root, "lblFaixaProd", "Label", &mut problems) },
            pnlUrl: Panel { id: handles::resolve(ui, root, "pnlUrl", "Panel", &mut problems) },
            cmbMetodo: ComboBox { id: handles::resolve(ui, root, "cmbMetodo", "ComboBox", &mut problems) },
            edtUrl: Edit { id: handles::resolve(ui, root, "edtUrl", "Edit", &mut problems) },
            btnEnviar: Button { id: handles::resolve(ui, root, "btnEnviar", "Button", &mut problems) },
            lblAviso: Label { id: handles::resolve(ui, root, "lblAviso", "Label", &mut problems) },
            tabRequisicao: TabControl { id: handles::resolve(ui, root, "tabRequisicao", "TabControl", &mut problems) },
            tabParams: TabItem { id: handles::resolve(ui, root, "tabParams", "TabItem", &mut problems) },
            memParams: CodeEditor { id: handles::resolve(ui, root, "memParams", "CodeEditor", &mut problems) },
            tabHeaders: TabItem { id: handles::resolve(ui, root, "tabHeaders", "TabItem", &mut problems) },
            memHeaders: CodeEditor { id: handles::resolve(ui, root, "memHeaders", "CodeEditor", &mut problems) },
            tabAuth: TabItem { id: handles::resolve(ui, root, "tabAuth", "TabItem", &mut problems) },
            pnlAuth: FlowLayout { id: handles::resolve(ui, root, "pnlAuth", "FlowLayout", &mut problems) },
            cmbAuth: ComboBox { id: handles::resolve(ui, root, "cmbAuth", "ComboBox", &mut problems) },
            cmbApiKeyOnde: ComboBox { id: handles::resolve(ui, root, "cmbApiKeyOnde", "ComboBox", &mut problems) },
            pnlAuth1: Panel { id: handles::resolve(ui, root, "pnlAuth1", "Panel", &mut problems) },
            lblAuth1: Label { id: handles::resolve(ui, root, "lblAuth1", "Label", &mut problems) },
            edtAuth1: Edit { id: handles::resolve(ui, root, "edtAuth1", "Edit", &mut problems) },
            pnlAuth2: Panel { id: handles::resolve(ui, root, "pnlAuth2", "Panel", &mut problems) },
            lblAuth2: Label { id: handles::resolve(ui, root, "lblAuth2", "Label", &mut problems) },
            edtAuth2: Edit { id: handles::resolve(ui, root, "edtAuth2", "Edit", &mut problems) },
            pnlOAuth2: Panel { id: handles::resolve(ui, root, "pnlOAuth2", "Panel", &mut problems) },
            pnlOAuthUrl: Panel { id: handles::resolve(ui, root, "pnlOAuthUrl", "Panel", &mut problems) },
            edtOAuthUrl: Edit { id: handles::resolve(ui, root, "edtOAuthUrl", "Edit", &mut problems) },
            btnObterToken: Button { id: handles::resolve(ui, root, "btnObterToken", "Button", &mut problems) },
            grdOAuth: GridLayout { id: handles::resolve(ui, root, "grdOAuth", "GridLayout", &mut problems) },
            edtOAuthId: Edit { id: handles::resolve(ui, root, "edtOAuthId", "Edit", &mut problems) },
            edtOAuthSegredo: Edit { id: handles::resolve(ui, root, "edtOAuthSegredo", "Edit", &mut problems) },
            edtOAuthEscopo: Edit { id: handles::resolve(ui, root, "edtOAuthEscopo", "Edit", &mut problems) },
            lblAuthHerdada: Label { id: handles::resolve(ui, root, "lblAuthHerdada", "Label", &mut problems) },
            tabBody: TabItem { id: handles::resolve(ui, root, "tabBody", "TabItem", &mut problems) },
            pnlCorpoTipo: Panel { id: handles::resolve(ui, root, "pnlCorpoTipo", "Panel", &mut problems) },
            cmbCorpo: ComboBox { id: handles::resolve(ui, root, "cmbCorpo", "ComboBox", &mut problems) },
            edtArquivo: Edit { id: handles::resolve(ui, root, "edtArquivo", "Edit", &mut problems) },
            btnArquivo: Button { id: handles::resolve(ui, root, "btnArquivo", "Button", &mut problems) },
            pnlGraphqlVars: Panel { id: handles::resolve(ui, root, "pnlGraphqlVars", "Panel", &mut problems) },
            lblGraphqlVars: Label { id: handles::resolve(ui, root, "lblGraphqlVars", "Label", &mut problems) },
            memGraphqlVariaveis: CodeEditor { id: handles::resolve(ui, root, "memGraphqlVariaveis", "CodeEditor", &mut problems) },
            memCorpo: CodeEditor { id: handles::resolve(ui, root, "memCorpo", "CodeEditor", &mut problems) },
            tabTestes: TabItem { id: handles::resolve(ui, root, "tabTestes", "TabItem", &mut problems) },
            lblTestes: Label { id: handles::resolve(ui, root, "lblTestes", "Label", &mut problems) },
            memTestes: CodeEditor { id: handles::resolve(ui, root, "memTestes", "CodeEditor", &mut problems) },
            tabScripts: TabItem { id: handles::resolve(ui, root, "tabScripts", "TabItem", &mut problems) },
            pnlScriptsTopo: FlowLayout { id: handles::resolve(ui, root, "pnlScriptsTopo", "FlowLayout", &mut problems) },
            cmbExemplo: ComboBox { id: handles::resolve(ui, root, "cmbExemplo", "ComboBox", &mut problems) },
            btnLigarScripts: Button { id: handles::resolve(ui, root, "btnLigarScripts", "Button", &mut problems) },
            lblScriptsAviso: Label { id: handles::resolve(ui, root, "lblScriptsAviso", "Label", &mut problems) },
            tabScriptsFase: TabControl { id: handles::resolve(ui, root, "tabScriptsFase", "TabControl", &mut problems) },
            tabPre: TabItem { id: handles::resolve(ui, root, "tabPre", "TabItem", &mut problems) },
            memPre: CodeEditor { id: handles::resolve(ui, root, "memPre", "CodeEditor", &mut problems) },
            tabPos: TabItem { id: handles::resolve(ui, root, "tabPos", "TabItem", &mut problems) },
            memPos: CodeEditor { id: handles::resolve(ui, root, "memPos", "CodeEditor", &mut problems) },
            tabOpcoes: TabItem { id: handles::resolve(ui, root, "tabOpcoes", "TabItem", &mut problems) },
            pnlTimeout: Panel { id: handles::resolve(ui, root, "pnlTimeout", "Panel", &mut problems) },
            lblTimeout: Label { id: handles::resolve(ui, root, "lblTimeout", "Label", &mut problems) },
            nbxTimeout: NumberBox { id: handles::resolve(ui, root, "nbxTimeout", "NumberBox", &mut problems) },
            pnlRedirecionar: FlowLayout { id: handles::resolve(ui, root, "pnlRedirecionar", "FlowLayout", &mut problems) },
            chkRedirecionar: CheckBox { id: handles::resolve(ui, root, "chkRedirecionar", "CheckBox", &mut problems) },
            lblMaxRedir: Label { id: handles::resolve(ui, root, "lblMaxRedir", "Label", &mut problems) },
            nbxMaxRedir: NumberBox { id: handles::resolve(ui, root, "nbxMaxRedir", "NumberBox", &mut problems) },
            pnlOpcoesCaixas: FlowLayout { id: handles::resolve(ui, root, "pnlOpcoesCaixas", "FlowLayout", &mut problems) },
            chkTlsInseguro: CheckBox { id: handles::resolve(ui, root, "chkTlsInseguro", "CheckBox", &mut problems) },
            chkCookies: CheckBox { id: handles::resolve(ui, root, "chkCookies", "CheckBox", &mut problems) },
            pnlProxy: Panel { id: handles::resolve(ui, root, "pnlProxy", "Panel", &mut problems) },
            lblProxy: Label { id: handles::resolve(ui, root, "lblProxy", "Label", &mut problems) },
            edtProxy: Edit { id: handles::resolve(ui, root, "edtProxy", "Edit", &mut problems) },
            pnlRepetir: FlowLayout { id: handles::resolve(ui, root, "pnlRepetir", "FlowLayout", &mut problems) },
            lblRepetir: Label { id: handles::resolve(ui, root, "lblRepetir", "Label", &mut problems) },
            nbxIntervalo: NumberBox { id: handles::resolve(ui, root, "nbxIntervalo", "NumberBox", &mut problems) },
            btnRepetir: Button { id: handles::resolve(ui, root, "btnRepetir", "Button", &mut problems) },
            splResposta: Splitter { id: handles::resolve(ui, root, "splResposta", "Splitter", &mut problems) },
            pnlResposta: Panel { id: handles::resolve(ui, root, "pnlResposta", "Panel", &mut problems) },
            pnlStatus: Panel { id: handles::resolve(ui, root, "pnlStatus", "Panel", &mut problems) },
            lblStatus: Label { id: handles::resolve(ui, root, "lblStatus", "Label", &mut problems) },
            btnSalvarResposta: Button { id: handles::resolve(ui, root, "btnSalvarResposta", "Button", &mut problems) },
            btnCopiarResposta: Button { id: handles::resolve(ui, root, "btnCopiarResposta", "Button", &mut problems) },
            btnVirarTeste: Button { id: handles::resolve(ui, root, "btnVirarTeste", "Button", &mut problems) },
            btnBaixar: Button { id: handles::resolve(ui, root, "btnBaixar", "Button", &mut problems) },
            btnAbrirResposta: Button { id: handles::resolve(ui, root, "btnAbrirResposta", "Button", &mut problems) },
            cmbVisao: ComboBox { id: handles::resolve(ui, root, "cmbVisao", "ComboBox", &mut problems) },
            tabResposta: TabControl { id: handles::resolve(ui, root, "tabResposta", "TabControl", &mut problems) },
            tabCorpoResposta: TabItem { id: handles::resolve(ui, root, "tabCorpoResposta", "TabItem", &mut problems) },
            estResposta: EmptyState { id: handles::resolve(ui, root, "estResposta", "EmptyState", &mut problems) },
            memResposta: CodeEditor { id: handles::resolve(ui, root, "memResposta", "CodeEditor", &mut problems) },
            imgResposta: Image { id: handles::resolve(ui, root, "imgResposta", "Image", &mut problems) },
            tabHeadersResposta: TabItem { id: handles::resolve(ui, root, "tabHeadersResposta", "TabItem", &mut problems) },
            memHeadersResposta: Memo { id: handles::resolve(ui, root, "memHeadersResposta", "Memo", &mut problems) },
            tabConsole: TabItem { id: handles::resolve(ui, root, "tabConsole", "TabItem", &mut problems) },
            pnlConsoleTopo: Panel { id: handles::resolve(ui, root, "pnlConsoleTopo", "Panel", &mut problems) },
            lblConsole: Label { id: handles::resolve(ui, root, "lblConsole", "Label", &mut problems) },
            btnLimparConsole: Button { id: handles::resolve(ui, root, "btnLimparConsole", "Button", &mut problems) },
            btnCopiarConsole: Button { id: handles::resolve(ui, root, "btnCopiarConsole", "Button", &mut problems) },
            memConsole: Memo { id: handles::resolve(ui, root, "memConsole", "Memo", &mut problems) },
            tabCodigo: TabItem { id: handles::resolve(ui, root, "tabCodigo", "TabItem", &mut problems) },
            pnlCodigoTopo: Panel { id: handles::resolve(ui, root, "pnlCodigoTopo", "Panel", &mut problems) },
            cmbCodigo: ComboBox { id: handles::resolve(ui, root, "cmbCodigo", "ComboBox", &mut problems) },
            lblCodigo: Label { id: handles::resolve(ui, root, "lblCodigo", "Label", &mut problems) },
            btnCopiarCodigo: Button { id: handles::resolve(ui, root, "btnCopiarCodigo", "Button", &mut problems) },
            memCodigoGerado: CodeEditor { id: handles::resolve(ui, root, "memCodigoGerado", "CodeEditor", &mut problems) },
            pnlWs: Panel { id: handles::resolve(ui, root, "pnlWs", "Panel", &mut problems) },
            edtWsMensagem: Edit { id: handles::resolve(ui, root, "edtWsMensagem", "Edit", &mut problems) },
            btnWsLimpar: Button { id: handles::resolve(ui, root, "btnWsLimpar", "Button", &mut problems) },
            btnWsEnviar: Button { id: handles::resolve(ui, root, "btnWsEnviar", "Button", &mut problems) },
            pnlPasta: Panel { id: handles::resolve(ui, root, "pnlPasta", "Panel", &mut problems) },
            pnlPastaAmbiente: FlowLayout { id: handles::resolve(ui, root, "pnlPastaAmbiente", "FlowLayout", &mut problems) },
            lblPastaAmbiente: Label { id: handles::resolve(ui, root, "lblPastaAmbiente", "Label", &mut problems) },
            cmbAmbientePasta: ComboBox { id: handles::resolve(ui, root, "cmbAmbientePasta", "ComboBox", &mut problems) },
            tabPasta: TabControl { id: handles::resolve(ui, root, "tabPasta", "TabControl", &mut problems) },
            tabAuthPasta: TabItem { id: handles::resolve(ui, root, "tabAuthPasta", "TabItem", &mut problems) },
            pnlAuthPastaTipo: FlowLayout { id: handles::resolve(ui, root, "pnlAuthPastaTipo", "FlowLayout", &mut problems) },
            cmbAuthPasta: ComboBox { id: handles::resolve(ui, root, "cmbAuthPasta", "ComboBox", &mut problems) },
            cmbApiKeyOndePasta: ComboBox { id: handles::resolve(ui, root, "cmbApiKeyOndePasta", "ComboBox", &mut problems) },
            pnlAuthPasta1: Panel { id: handles::resolve(ui, root, "pnlAuthPasta1", "Panel", &mut problems) },
            lblAuthPasta1: Label { id: handles::resolve(ui, root, "lblAuthPasta1", "Label", &mut problems) },
            edtAuthPasta1: Edit { id: handles::resolve(ui, root, "edtAuthPasta1", "Edit", &mut problems) },
            pnlAuthPasta2: Panel { id: handles::resolve(ui, root, "pnlAuthPasta2", "Panel", &mut problems) },
            lblAuthPasta2: Label { id: handles::resolve(ui, root, "lblAuthPasta2", "Label", &mut problems) },
            edtAuthPasta2: Edit { id: handles::resolve(ui, root, "edtAuthPasta2", "Edit", &mut problems) },
            lblAuthPastaDica: Label { id: handles::resolve(ui, root, "lblAuthPastaDica", "Label", &mut problems) },
            tabHeadersPasta: TabItem { id: handles::resolve(ui, root, "tabHeadersPasta", "TabItem", &mut problems) },
            memHeadersPasta: CodeEditor { id: handles::resolve(ui, root, "memHeadersPasta", "CodeEditor", &mut problems) },
            tabVariaveisPasta: TabItem { id: handles::resolve(ui, root, "tabVariaveisPasta", "TabItem", &mut problems) },
            pnlVarPastaTopo: FlowLayout { id: handles::resolve(ui, root, "pnlVarPastaTopo", "FlowLayout", &mut problems) },
            lblVarPastaAmbiente: Label { id: handles::resolve(ui, root, "lblVarPastaAmbiente", "Label", &mut problems) },
            cmbVarPastaAmbiente: ComboBox { id: handles::resolve(ui, root, "cmbVarPastaAmbiente", "ComboBox", &mut problems) },
            pnlVarPastaAcoes: FlowLayout { id: handles::resolve(ui, root, "pnlVarPastaAcoes", "FlowLayout", &mut problems) },
            btnNovaVarPasta: Button { id: handles::resolve(ui, root, "btnNovaVarPasta", "Button", &mut problems) },
            btnExcluirVarPasta: Button { id: handles::resolve(ui, root, "btnExcluirVarPasta", "Button", &mut problems) },
            chkVarTextoPasta: CheckBox { id: handles::resolve(ui, root, "chkVarTextoPasta", "CheckBox", &mut problems) },
            lblVarDicaPasta: Label { id: handles::resolve(ui, root, "lblVarDicaPasta", "Label", &mut problems) },
            grdVarPasta: DataGrid { id: handles::resolve(ui, root, "grdVarPasta", "DataGrid", &mut problems) },
            memVariaveisPasta: CodeEditor { id: handles::resolve(ui, root, "memVariaveisPasta", "CodeEditor", &mut problems) },
            tabScriptsPasta: TabItem { id: handles::resolve(ui, root, "tabScriptsPasta", "TabItem", &mut problems) },
            pnlScriptsTopoPasta: FlowLayout { id: handles::resolve(ui, root, "pnlScriptsTopoPasta", "FlowLayout", &mut problems) },
            cmbExemploPasta: ComboBox { id: handles::resolve(ui, root, "cmbExemploPasta", "ComboBox", &mut problems) },
            btnLigarScriptsPasta: Button { id: handles::resolve(ui, root, "btnLigarScriptsPasta", "Button", &mut problems) },
            lblScriptsAvisoPasta: Label { id: handles::resolve(ui, root, "lblScriptsAvisoPasta", "Label", &mut problems) },
            tabScriptsFasePasta: TabControl { id: handles::resolve(ui, root, "tabScriptsFasePasta", "TabControl", &mut problems) },
            tabPrePasta: TabItem { id: handles::resolve(ui, root, "tabPrePasta", "TabItem", &mut problems) },
            memPrePasta: CodeEditor { id: handles::resolve(ui, root, "memPrePasta", "CodeEditor", &mut problems) },
            tabPosPasta: TabItem { id: handles::resolve(ui, root, "tabPosPasta", "TabItem", &mut problems) },
            memPosPasta: CodeEditor { id: handles::resolve(ui, root, "memPosPasta", "CodeEditor", &mut problems) },
            tabRunnerPasta: TabItem { id: handles::resolve(ui, root, "tabRunnerPasta", "TabItem", &mut problems) },
            pnlRunner: Panel { id: handles::resolve(ui, root, "pnlRunner", "Panel", &mut problems) },
            pnlRunnerTopo: Panel { id: handles::resolve(ui, root, "pnlRunnerTopo", "Panel", &mut problems) },
            btnRodarRunner: Button { id: handles::resolve(ui, root, "btnRodarRunner", "Button", &mut problems) },
            btnRelatorio: Button { id: handles::resolve(ui, root, "btnRelatorio", "Button", &mut problems) },
            cmbRunnerPasso: ComboBox { id: handles::resolve(ui, root, "cmbRunnerPasso", "ComboBox", &mut problems) },
            lblRunner: Label { id: handles::resolve(ui, root, "lblRunner", "Label", &mut problems) },
            lblRunnerAviso: Label { id: handles::resolve(ui, root, "lblRunnerAviso", "Label", &mut problems) },
            memRelatorio: CodeEditor { id: handles::resolve(ui, root, "memRelatorio", "CodeEditor", &mut problems) },
            memRunner: CodeEditor { id: handles::resolve(ui, root, "memRunner", "CodeEditor", &mut problems) },
            pnlWorkspace: Panel { id: handles::resolve(ui, root, "pnlWorkspace", "Panel", &mut problems) },
            tabWorkspace: TabControl { id: handles::resolve(ui, root, "tabWorkspace", "TabControl", &mut problems) },
            tabAmbientes: TabItem { id: handles::resolve(ui, root, "tabAmbientes", "TabItem", &mut problems) },
            pnlAmbientesTopo: FlowLayout { id: handles::resolve(ui, root, "pnlAmbientesTopo", "FlowLayout", &mut problems) },
            cmbAmbienteEditar: ComboBox { id: handles::resolve(ui, root, "cmbAmbienteEditar", "ComboBox", &mut problems) },
            edtNomeAmbiente: Edit { id: handles::resolve(ui, root, "edtNomeAmbiente", "Edit", &mut problems) },
            btnNovoAmbiente: Button { id: handles::resolve(ui, root, "btnNovoAmbiente", "Button", &mut problems) },
            btnExcluirAmbiente: Button { id: handles::resolve(ui, root, "btnExcluirAmbiente", "Button", &mut problems) },
            chkProducao: CheckBox { id: handles::resolve(ui, root, "chkProducao", "CheckBox", &mut problems) },
            pnlVarAmbienteAcoes: FlowLayout { id: handles::resolve(ui, root, "pnlVarAmbienteAcoes", "FlowLayout", &mut problems) },
            btnNovaVarAmbiente: Button { id: handles::resolve(ui, root, "btnNovaVarAmbiente", "Button", &mut problems) },
            btnExcluirVarAmbiente: Button { id: handles::resolve(ui, root, "btnExcluirVarAmbiente", "Button", &mut problems) },
            chkVarTextoAmbiente: CheckBox { id: handles::resolve(ui, root, "chkVarTextoAmbiente", "CheckBox", &mut problems) },
            lblVarDicaAmbiente: Label { id: handles::resolve(ui, root, "lblVarDicaAmbiente", "Label", &mut problems) },
            grdVarAmbiente: DataGrid { id: handles::resolve(ui, root, "grdVarAmbiente", "DataGrid", &mut problems) },
            memVariaveisAmbiente: CodeEditor { id: handles::resolve(ui, root, "memVariaveisAmbiente", "CodeEditor", &mut problems) },
            tabGlobais: TabItem { id: handles::resolve(ui, root, "tabGlobais", "TabItem", &mut problems) },
            pnlVarGlobaisAcoes: FlowLayout { id: handles::resolve(ui, root, "pnlVarGlobaisAcoes", "FlowLayout", &mut problems) },
            btnNovaVarGlobais: Button { id: handles::resolve(ui, root, "btnNovaVarGlobais", "Button", &mut problems) },
            btnExcluirVarGlobais: Button { id: handles::resolve(ui, root, "btnExcluirVarGlobais", "Button", &mut problems) },
            chkVarTextoGlobais: CheckBox { id: handles::resolve(ui, root, "chkVarTextoGlobais", "CheckBox", &mut problems) },
            lblVarDicaGlobais: Label { id: handles::resolve(ui, root, "lblVarDicaGlobais", "Label", &mut problems) },
            grdVarGlobais: DataGrid { id: handles::resolve(ui, root, "grdVarGlobais", "DataGrid", &mut problems) },
            memGlobais: CodeEditor { id: handles::resolve(ui, root, "memGlobais", "CodeEditor", &mut problems) },
            tabHistorico: TabItem { id: handles::resolve(ui, root, "tabHistorico", "TabItem", &mut problems) },
            pnlHistoricoTopo: Panel { id: handles::resolve(ui, root, "pnlHistoricoTopo", "Panel", &mut problems) },
            lblHistorico: Label { id: handles::resolve(ui, root, "lblHistorico", "Label", &mut problems) },
            btnLimparHistorico: Button { id: handles::resolve(ui, root, "btnLimparHistorico", "Button", &mut problems) },
            lstHistorico: ListBox { id: handles::resolve(ui, root, "lstHistorico", "ListBox", &mut problems) },
            tabCookies: TabItem { id: handles::resolve(ui, root, "tabCookies", "TabItem", &mut problems) },
            pnlCookiesTopo: Panel { id: handles::resolve(ui, root, "pnlCookiesTopo", "Panel", &mut problems) },
            lblCookies: Label { id: handles::resolve(ui, root, "lblCookies", "Label", &mut problems) },
            btnLimparCookies: Button { id: handles::resolve(ui, root, "btnLimparCookies", "Button", &mut problems) },
            memCookies: Memo { id: handles::resolve(ui, root, "memCookies", "Memo", &mut problems) },
            tabRunnerWorkspace: TabItem { id: handles::resolve(ui, root, "tabRunnerWorkspace", "TabItem", &mut problems) },
            tabResumo: TabItem { id: handles::resolve(ui, root, "tabResumo", "TabItem", &mut problems) },
            pnlResumo: FlowLayout { id: handles::resolve(ui, root, "pnlResumo", "FlowLayout", &mut problems) },
            pnlResumoRaiz: Panel { id: handles::resolve(ui, root, "pnlResumoRaiz", "Panel", &mut problems) },
            lblResumoRaizTitulo: Label { id: handles::resolve(ui, root, "lblResumoRaizTitulo", "Label", &mut problems) },
            lblResumoRaiz: Label { id: handles::resolve(ui, root, "lblResumoRaiz", "Label", &mut problems) },
            pnlResumoPastas: Panel { id: handles::resolve(ui, root, "pnlResumoPastas", "Panel", &mut problems) },
            lblResumoPastasTitulo: Label { id: handles::resolve(ui, root, "lblResumoPastasTitulo", "Label", &mut problems) },
            lblResumoPastas: Label { id: handles::resolve(ui, root, "lblResumoPastas", "Label", &mut problems) },
            pnlResumoRequisicoes: Panel { id: handles::resolve(ui, root, "pnlResumoRequisicoes", "Panel", &mut problems) },
            lblResumoRequisicoesTitulo: Label { id: handles::resolve(ui, root, "lblResumoRequisicoesTitulo", "Label", &mut problems) },
            lblResumoRequisicoes: Label { id: handles::resolve(ui, root, "lblResumoRequisicoes", "Label", &mut problems) },
            pnlResumoAmbientes: Panel { id: handles::resolve(ui, root, "pnlResumoAmbientes", "Panel", &mut problems) },
            lblResumoAmbientesTitulo: Label { id: handles::resolve(ui, root, "lblResumoAmbientesTitulo", "Label", &mut problems) },
            lblResumoAmbientes: Label { id: handles::resolve(ui, root, "lblResumoAmbientes", "Label", &mut problems) },
            pnlResumoHistorico: Panel { id: handles::resolve(ui, root, "pnlResumoHistorico", "Panel", &mut problems) },
            lblResumoHistoricoTitulo: Label { id: handles::resolve(ui, root, "lblResumoHistoricoTitulo", "Label", &mut problems) },
            lblResumoHistorico: Label { id: handles::resolve(ui, root, "lblResumoHistorico", "Label", &mut problems) },
            lblResumoAmbiente: Label { id: handles::resolve(ui, root, "lblResumoAmbiente", "Label", &mut problems) },
            tabAssistente: TabItem { id: handles::resolve(ui, root, "tabAssistente", "TabItem", &mut problems) },
            chkMcp: CheckBox { id: handles::resolve(ui, root, "chkMcp", "CheckBox", &mut problems) },
            lblMcpInfo: Label { id: handles::resolve(ui, root, "lblMcpInfo", "Label", &mut problems) },
            lblMcpRegistroTitulo: Label { id: handles::resolve(ui, root, "lblMcpRegistroTitulo", "Label", &mut problems) },
            memMcpRegistro: Memo { id: handles::resolve(ui, root, "memMcpRegistro", "Memo", &mut problems) },
            tmrRunner: Timer { id: handles::resolve(ui, root, "tmrRunner", "Timer", &mut problems) },
            dlgRelatorio: SaveDialog { id: handles::resolve(ui, root, "dlgRelatorio", "SaveDialog", &mut problems) },
            dlgBaixar: SaveDialog { id: handles::resolve(ui, root, "dlgBaixar", "SaveDialog", &mut problems) },
            tmrBaixar: Timer { id: handles::resolve(ui, root, "tmrBaixar", "Timer", &mut problems) },
            tmrRepetir: Timer { id: handles::resolve(ui, root, "tmrRepetir", "Timer", &mut problems) },
            mnuItem: PopupMenu { id: handles::resolve(ui, root, "mnuItem", "PopupMenu", &mut problems) },
            mniRenomear: MenuItem { id: handles::resolve(ui, root, "mniRenomear", "MenuItem", &mut problems) },
            mniDuplicar: MenuItem { id: handles::resolve(ui, root, "mniDuplicar", "MenuItem", &mut problems) },
            mniCopiarCurl: MenuItem { id: handles::resolve(ui, root, "mniCopiarCurl", "MenuItem", &mut problems) },
            mniSep1: MenuItem { id: handles::resolve(ui, root, "mniSep1", "MenuItem", &mut problems) },
            mniMoverCima: MenuItem { id: handles::resolve(ui, root, "mniMoverCima", "MenuItem", &mut problems) },
            mniMoverBaixo: MenuItem { id: handles::resolve(ui, root, "mniMoverBaixo", "MenuItem", &mut problems) },
            mniMoverFora: MenuItem { id: handles::resolve(ui, root, "mniMoverFora", "MenuItem", &mut problems) },
            mniSep2: MenuItem { id: handles::resolve(ui, root, "mniSep2", "MenuItem", &mut problems) },
            mniExcluir: MenuItem { id: handles::resolve(ui, root, "mniExcluir", "MenuItem", &mut problems) },
            cdsVarGlobais: ClientDataSet { id: handles::resolve(ui, root, "cdsVarGlobais", "ClientDataSet", &mut problems) },
            cdsVarGlobaisId: Field { id: handles::resolve(ui, root, "cdsVarGlobaisId", "Field", &mut problems) },
            cdsVarGlobaisChave: Field { id: handles::resolve(ui, root, "cdsVarGlobaisChave", "Field", &mut problems) },
            cdsVarGlobaisValor: Field { id: handles::resolve(ui, root, "cdsVarGlobaisValor", "Field", &mut problems) },
            cdsVarGlobaisDescricao: Field { id: handles::resolve(ui, root, "cdsVarGlobaisDescricao", "Field", &mut problems) },
            cdsVarGlobaisSecreto: Field { id: handles::resolve(ui, root, "cdsVarGlobaisSecreto", "Field", &mut problems) },
            dsVarGlobais: DataSource { id: handles::resolve(ui, root, "dsVarGlobais", "DataSource", &mut problems) },
            cdsVarAmbiente: ClientDataSet { id: handles::resolve(ui, root, "cdsVarAmbiente", "ClientDataSet", &mut problems) },
            cdsVarAmbienteId: Field { id: handles::resolve(ui, root, "cdsVarAmbienteId", "Field", &mut problems) },
            cdsVarAmbienteChave: Field { id: handles::resolve(ui, root, "cdsVarAmbienteChave", "Field", &mut problems) },
            cdsVarAmbienteValor: Field { id: handles::resolve(ui, root, "cdsVarAmbienteValor", "Field", &mut problems) },
            cdsVarAmbienteDescricao: Field { id: handles::resolve(ui, root, "cdsVarAmbienteDescricao", "Field", &mut problems) },
            cdsVarAmbienteSecreto: Field { id: handles::resolve(ui, root, "cdsVarAmbienteSecreto", "Field", &mut problems) },
            dsVarAmbiente: DataSource { id: handles::resolve(ui, root, "dsVarAmbiente", "DataSource", &mut problems) },
            cdsVarPasta: ClientDataSet { id: handles::resolve(ui, root, "cdsVarPasta", "ClientDataSet", &mut problems) },
            cdsVarPastaId: Field { id: handles::resolve(ui, root, "cdsVarPastaId", "Field", &mut problems) },
            cdsVarPastaChave: Field { id: handles::resolve(ui, root, "cdsVarPastaChave", "Field", &mut problems) },
            cdsVarPastaValor: Field { id: handles::resolve(ui, root, "cdsVarPastaValor", "Field", &mut problems) },
            cdsVarPastaDescricao: Field { id: handles::resolve(ui, root, "cdsVarPastaDescricao", "Field", &mut problems) },
            cdsVarPastaSecreto: Field { id: handles::resolve(ui, root, "cdsVarPastaSecreto", "Field", &mut problems) },
            dsVarPasta: DataSource { id: handles::resolve(ui, root, "dsVarPasta", "DataSource", &mut problems) },
            tmrMcp: Timer { id: handles::resolve(ui, root, "tmrMcp", "Timer", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmHttp não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmHttpComponents {
            form: instance.form,
            tmrWs: instance.tmrWs,
            dlgImportar: instance.dlgImportar,
            dlgExportar: instance.dlgExportar,
            tmrGravar: instance.tmrGravar,
            clpArea: instance.clpArea,
            dlgArquivo: instance.dlgArquivo,
            dlgSalvarResposta: instance.dlgSalvarResposta,
            pnlColecao: instance.pnlColecao,
            pnlAcoesColecao: instance.pnlAcoesColecao,
            btnNovaRequisicao: instance.btnNovaRequisicao,
            btnNovaPasta: instance.btnNovaPasta,
            btnDuplicar: instance.btnDuplicar,
            btnExcluir: instance.btnExcluir,
            btnMenuItem: instance.btnMenuItem,
            btnColarCurl: instance.btnColarCurl,
            btnImportar: instance.btnImportar,
            btnExportar: instance.btnExportar,
            btnTemplateCrud: instance.btnTemplateCrud,
            pnlAmbiente: instance.pnlAmbiente,
            cmbAmbiente: instance.cmbAmbiente,
            edtBusca: instance.edtBusca,
            pnlRenomear: instance.pnlRenomear,
            edtRenomear: instance.edtRenomear,
            lblColecaoAviso: instance.lblColecaoAviso,
            trvColecao: instance.trvColecao,
            edtQaCaminho: instance.edtQaCaminho,
            splColecao: instance.splColecao,
            pnlEditor: instance.pnlEditor,
            pnlConfirma: instance.pnlConfirma,
            lblConfirma: instance.lblConfirma,
            btnConfirmaNao: instance.btnConfirmaNao,
            btnConfirmaSim: instance.btnConfirmaSim,
            pnlCurl: instance.pnlCurl,
            pnlCurlTopo: instance.pnlCurlTopo,
            lblCurl: instance.lblCurl,
            btnCurlFechar: instance.btnCurlFechar,
            btnCurlCriar: instance.btnCurlCriar,
            memCurl: instance.memCurl,
            pnlNome: instance.pnlNome,
            cmbAmbienteReq: instance.cmbAmbienteReq,
            edtNome: instance.edtNome,
            estVazio: instance.estVazio,
            pnlRequisicao: instance.pnlRequisicao,
            pnlFaixaProd: instance.pnlFaixaProd,
            lblFaixaProd: instance.lblFaixaProd,
            pnlUrl: instance.pnlUrl,
            cmbMetodo: instance.cmbMetodo,
            edtUrl: instance.edtUrl,
            btnEnviar: instance.btnEnviar,
            lblAviso: instance.lblAviso,
            tabRequisicao: instance.tabRequisicao,
            tabParams: instance.tabParams,
            memParams: instance.memParams,
            tabHeaders: instance.tabHeaders,
            memHeaders: instance.memHeaders,
            tabAuth: instance.tabAuth,
            pnlAuth: instance.pnlAuth,
            cmbAuth: instance.cmbAuth,
            cmbApiKeyOnde: instance.cmbApiKeyOnde,
            pnlAuth1: instance.pnlAuth1,
            lblAuth1: instance.lblAuth1,
            edtAuth1: instance.edtAuth1,
            pnlAuth2: instance.pnlAuth2,
            lblAuth2: instance.lblAuth2,
            edtAuth2: instance.edtAuth2,
            pnlOAuth2: instance.pnlOAuth2,
            pnlOAuthUrl: instance.pnlOAuthUrl,
            edtOAuthUrl: instance.edtOAuthUrl,
            btnObterToken: instance.btnObterToken,
            grdOAuth: instance.grdOAuth,
            edtOAuthId: instance.edtOAuthId,
            edtOAuthSegredo: instance.edtOAuthSegredo,
            edtOAuthEscopo: instance.edtOAuthEscopo,
            lblAuthHerdada: instance.lblAuthHerdada,
            tabBody: instance.tabBody,
            pnlCorpoTipo: instance.pnlCorpoTipo,
            cmbCorpo: instance.cmbCorpo,
            edtArquivo: instance.edtArquivo,
            btnArquivo: instance.btnArquivo,
            pnlGraphqlVars: instance.pnlGraphqlVars,
            lblGraphqlVars: instance.lblGraphqlVars,
            memGraphqlVariaveis: instance.memGraphqlVariaveis,
            memCorpo: instance.memCorpo,
            tabTestes: instance.tabTestes,
            lblTestes: instance.lblTestes,
            memTestes: instance.memTestes,
            tabScripts: instance.tabScripts,
            pnlScriptsTopo: instance.pnlScriptsTopo,
            cmbExemplo: instance.cmbExemplo,
            btnLigarScripts: instance.btnLigarScripts,
            lblScriptsAviso: instance.lblScriptsAviso,
            tabScriptsFase: instance.tabScriptsFase,
            tabPre: instance.tabPre,
            memPre: instance.memPre,
            tabPos: instance.tabPos,
            memPos: instance.memPos,
            tabOpcoes: instance.tabOpcoes,
            pnlTimeout: instance.pnlTimeout,
            lblTimeout: instance.lblTimeout,
            nbxTimeout: instance.nbxTimeout,
            pnlRedirecionar: instance.pnlRedirecionar,
            chkRedirecionar: instance.chkRedirecionar,
            lblMaxRedir: instance.lblMaxRedir,
            nbxMaxRedir: instance.nbxMaxRedir,
            pnlOpcoesCaixas: instance.pnlOpcoesCaixas,
            chkTlsInseguro: instance.chkTlsInseguro,
            chkCookies: instance.chkCookies,
            pnlProxy: instance.pnlProxy,
            lblProxy: instance.lblProxy,
            edtProxy: instance.edtProxy,
            pnlRepetir: instance.pnlRepetir,
            lblRepetir: instance.lblRepetir,
            nbxIntervalo: instance.nbxIntervalo,
            btnRepetir: instance.btnRepetir,
            splResposta: instance.splResposta,
            pnlResposta: instance.pnlResposta,
            pnlStatus: instance.pnlStatus,
            lblStatus: instance.lblStatus,
            btnSalvarResposta: instance.btnSalvarResposta,
            btnCopiarResposta: instance.btnCopiarResposta,
            btnVirarTeste: instance.btnVirarTeste,
            btnBaixar: instance.btnBaixar,
            btnAbrirResposta: instance.btnAbrirResposta,
            cmbVisao: instance.cmbVisao,
            tabResposta: instance.tabResposta,
            tabCorpoResposta: instance.tabCorpoResposta,
            estResposta: instance.estResposta,
            memResposta: instance.memResposta,
            imgResposta: instance.imgResposta,
            tabHeadersResposta: instance.tabHeadersResposta,
            memHeadersResposta: instance.memHeadersResposta,
            tabConsole: instance.tabConsole,
            pnlConsoleTopo: instance.pnlConsoleTopo,
            lblConsole: instance.lblConsole,
            btnLimparConsole: instance.btnLimparConsole,
            btnCopiarConsole: instance.btnCopiarConsole,
            memConsole: instance.memConsole,
            tabCodigo: instance.tabCodigo,
            pnlCodigoTopo: instance.pnlCodigoTopo,
            cmbCodigo: instance.cmbCodigo,
            lblCodigo: instance.lblCodigo,
            btnCopiarCodigo: instance.btnCopiarCodigo,
            memCodigoGerado: instance.memCodigoGerado,
            pnlWs: instance.pnlWs,
            edtWsMensagem: instance.edtWsMensagem,
            btnWsLimpar: instance.btnWsLimpar,
            btnWsEnviar: instance.btnWsEnviar,
            pnlPasta: instance.pnlPasta,
            pnlPastaAmbiente: instance.pnlPastaAmbiente,
            lblPastaAmbiente: instance.lblPastaAmbiente,
            cmbAmbientePasta: instance.cmbAmbientePasta,
            tabPasta: instance.tabPasta,
            tabAuthPasta: instance.tabAuthPasta,
            pnlAuthPastaTipo: instance.pnlAuthPastaTipo,
            cmbAuthPasta: instance.cmbAuthPasta,
            cmbApiKeyOndePasta: instance.cmbApiKeyOndePasta,
            pnlAuthPasta1: instance.pnlAuthPasta1,
            lblAuthPasta1: instance.lblAuthPasta1,
            edtAuthPasta1: instance.edtAuthPasta1,
            pnlAuthPasta2: instance.pnlAuthPasta2,
            lblAuthPasta2: instance.lblAuthPasta2,
            edtAuthPasta2: instance.edtAuthPasta2,
            lblAuthPastaDica: instance.lblAuthPastaDica,
            tabHeadersPasta: instance.tabHeadersPasta,
            memHeadersPasta: instance.memHeadersPasta,
            tabVariaveisPasta: instance.tabVariaveisPasta,
            pnlVarPastaTopo: instance.pnlVarPastaTopo,
            lblVarPastaAmbiente: instance.lblVarPastaAmbiente,
            cmbVarPastaAmbiente: instance.cmbVarPastaAmbiente,
            pnlVarPastaAcoes: instance.pnlVarPastaAcoes,
            btnNovaVarPasta: instance.btnNovaVarPasta,
            btnExcluirVarPasta: instance.btnExcluirVarPasta,
            chkVarTextoPasta: instance.chkVarTextoPasta,
            lblVarDicaPasta: instance.lblVarDicaPasta,
            grdVarPasta: instance.grdVarPasta,
            memVariaveisPasta: instance.memVariaveisPasta,
            tabScriptsPasta: instance.tabScriptsPasta,
            pnlScriptsTopoPasta: instance.pnlScriptsTopoPasta,
            cmbExemploPasta: instance.cmbExemploPasta,
            btnLigarScriptsPasta: instance.btnLigarScriptsPasta,
            lblScriptsAvisoPasta: instance.lblScriptsAvisoPasta,
            tabScriptsFasePasta: instance.tabScriptsFasePasta,
            tabPrePasta: instance.tabPrePasta,
            memPrePasta: instance.memPrePasta,
            tabPosPasta: instance.tabPosPasta,
            memPosPasta: instance.memPosPasta,
            tabRunnerPasta: instance.tabRunnerPasta,
            pnlRunner: instance.pnlRunner,
            pnlRunnerTopo: instance.pnlRunnerTopo,
            btnRodarRunner: instance.btnRodarRunner,
            btnRelatorio: instance.btnRelatorio,
            cmbRunnerPasso: instance.cmbRunnerPasso,
            lblRunner: instance.lblRunner,
            lblRunnerAviso: instance.lblRunnerAviso,
            memRelatorio: instance.memRelatorio,
            memRunner: instance.memRunner,
            pnlWorkspace: instance.pnlWorkspace,
            tabWorkspace: instance.tabWorkspace,
            tabAmbientes: instance.tabAmbientes,
            pnlAmbientesTopo: instance.pnlAmbientesTopo,
            cmbAmbienteEditar: instance.cmbAmbienteEditar,
            edtNomeAmbiente: instance.edtNomeAmbiente,
            btnNovoAmbiente: instance.btnNovoAmbiente,
            btnExcluirAmbiente: instance.btnExcluirAmbiente,
            chkProducao: instance.chkProducao,
            pnlVarAmbienteAcoes: instance.pnlVarAmbienteAcoes,
            btnNovaVarAmbiente: instance.btnNovaVarAmbiente,
            btnExcluirVarAmbiente: instance.btnExcluirVarAmbiente,
            chkVarTextoAmbiente: instance.chkVarTextoAmbiente,
            lblVarDicaAmbiente: instance.lblVarDicaAmbiente,
            grdVarAmbiente: instance.grdVarAmbiente,
            memVariaveisAmbiente: instance.memVariaveisAmbiente,
            tabGlobais: instance.tabGlobais,
            pnlVarGlobaisAcoes: instance.pnlVarGlobaisAcoes,
            btnNovaVarGlobais: instance.btnNovaVarGlobais,
            btnExcluirVarGlobais: instance.btnExcluirVarGlobais,
            chkVarTextoGlobais: instance.chkVarTextoGlobais,
            lblVarDicaGlobais: instance.lblVarDicaGlobais,
            grdVarGlobais: instance.grdVarGlobais,
            memGlobais: instance.memGlobais,
            tabHistorico: instance.tabHistorico,
            pnlHistoricoTopo: instance.pnlHistoricoTopo,
            lblHistorico: instance.lblHistorico,
            btnLimparHistorico: instance.btnLimparHistorico,
            lstHistorico: instance.lstHistorico,
            tabCookies: instance.tabCookies,
            pnlCookiesTopo: instance.pnlCookiesTopo,
            lblCookies: instance.lblCookies,
            btnLimparCookies: instance.btnLimparCookies,
            memCookies: instance.memCookies,
            tabRunnerWorkspace: instance.tabRunnerWorkspace,
            tabResumo: instance.tabResumo,
            pnlResumo: instance.pnlResumo,
            pnlResumoRaiz: instance.pnlResumoRaiz,
            lblResumoRaizTitulo: instance.lblResumoRaizTitulo,
            lblResumoRaiz: instance.lblResumoRaiz,
            pnlResumoPastas: instance.pnlResumoPastas,
            lblResumoPastasTitulo: instance.lblResumoPastasTitulo,
            lblResumoPastas: instance.lblResumoPastas,
            pnlResumoRequisicoes: instance.pnlResumoRequisicoes,
            lblResumoRequisicoesTitulo: instance.lblResumoRequisicoesTitulo,
            lblResumoRequisicoes: instance.lblResumoRequisicoes,
            pnlResumoAmbientes: instance.pnlResumoAmbientes,
            lblResumoAmbientesTitulo: instance.lblResumoAmbientesTitulo,
            lblResumoAmbientes: instance.lblResumoAmbientes,
            pnlResumoHistorico: instance.pnlResumoHistorico,
            lblResumoHistoricoTitulo: instance.lblResumoHistoricoTitulo,
            lblResumoHistorico: instance.lblResumoHistorico,
            lblResumoAmbiente: instance.lblResumoAmbiente,
            tabAssistente: instance.tabAssistente,
            chkMcp: instance.chkMcp,
            lblMcpInfo: instance.lblMcpInfo,
            lblMcpRegistroTitulo: instance.lblMcpRegistroTitulo,
            memMcpRegistro: instance.memMcpRegistro,
            tmrRunner: instance.tmrRunner,
            dlgRelatorio: instance.dlgRelatorio,
            dlgBaixar: instance.dlgBaixar,
            tmrBaixar: instance.tmrBaixar,
            tmrRepetir: instance.tmrRepetir,
            mnuItem: instance.mnuItem,
            mniRenomear: instance.mniRenomear,
            mniDuplicar: instance.mniDuplicar,
            mniCopiarCurl: instance.mniCopiarCurl,
            mniSep1: instance.mniSep1,
            mniMoverCima: instance.mniMoverCima,
            mniMoverBaixo: instance.mniMoverBaixo,
            mniMoverFora: instance.mniMoverFora,
            mniSep2: instance.mniSep2,
            mniExcluir: instance.mniExcluir,
            cdsVarGlobais: instance.cdsVarGlobais,
            cdsVarGlobaisId: instance.cdsVarGlobaisId,
            cdsVarGlobaisChave: instance.cdsVarGlobaisChave,
            cdsVarGlobaisValor: instance.cdsVarGlobaisValor,
            cdsVarGlobaisDescricao: instance.cdsVarGlobaisDescricao,
            cdsVarGlobaisSecreto: instance.cdsVarGlobaisSecreto,
            dsVarGlobais: instance.dsVarGlobais,
            cdsVarAmbiente: instance.cdsVarAmbiente,
            cdsVarAmbienteId: instance.cdsVarAmbienteId,
            cdsVarAmbienteChave: instance.cdsVarAmbienteChave,
            cdsVarAmbienteValor: instance.cdsVarAmbienteValor,
            cdsVarAmbienteDescricao: instance.cdsVarAmbienteDescricao,
            cdsVarAmbienteSecreto: instance.cdsVarAmbienteSecreto,
            dsVarAmbiente: instance.dsVarAmbiente,
            cdsVarPasta: instance.cdsVarPasta,
            cdsVarPastaId: instance.cdsVarPastaId,
            cdsVarPastaChave: instance.cdsVarPastaChave,
            cdsVarPastaValor: instance.cdsVarPastaValor,
            cdsVarPastaDescricao: instance.cdsVarPastaDescricao,
            cdsVarPastaSecreto: instance.cdsVarPastaSecreto,
            dsVarPasta: instance.dsVarPasta,
            tmrMcp: instance.tmrMcp,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmHttp aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmHttp chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmHttpComponents> {
        ui.form_components(ui.find_path("frmHttp")?)
    }

    /// Cria o frmHttp (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmHttp")
    }

    /// Cria mais um frmHttp dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmHttp`, `frmHttp2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmHttpComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmHttp")?;
        let name = ui.free_name_in(parent, "frmHttp");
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

    /// Os componentes de uma instância do frmHttp (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmHttpComponents> {
        ui.form_components(root)
    }

    /// O frmHttp aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmHttp, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmHttp> {
        ui.form_instance(ui.find_path("frmHttp")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmHttp> {
        let form = ui.find_path("frmHttp")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnNovaRequisicao" => Some(self.btnNovaRequisicao),
            "btnNovaPasta" => Some(self.btnNovaPasta),
            "btnDuplicar" => Some(self.btnDuplicar),
            "btnExcluir" => Some(self.btnExcluir),
            "btnMenuItem" => Some(self.btnMenuItem),
            "btnColarCurl" => Some(self.btnColarCurl),
            "btnImportar" => Some(self.btnImportar),
            "btnExportar" => Some(self.btnExportar),
            "btnTemplateCrud" => Some(self.btnTemplateCrud),
            "btnConfirmaNao" => Some(self.btnConfirmaNao),
            "btnConfirmaSim" => Some(self.btnConfirmaSim),
            "btnCurlFechar" => Some(self.btnCurlFechar),
            "btnCurlCriar" => Some(self.btnCurlCriar),
            "btnEnviar" => Some(self.btnEnviar),
            "btnObterToken" => Some(self.btnObterToken),
            "btnArquivo" => Some(self.btnArquivo),
            "btnLigarScripts" => Some(self.btnLigarScripts),
            "btnRepetir" => Some(self.btnRepetir),
            "btnSalvarResposta" => Some(self.btnSalvarResposta),
            "btnCopiarResposta" => Some(self.btnCopiarResposta),
            "btnVirarTeste" => Some(self.btnVirarTeste),
            "btnBaixar" => Some(self.btnBaixar),
            "btnAbrirResposta" => Some(self.btnAbrirResposta),
            "btnLimparConsole" => Some(self.btnLimparConsole),
            "btnCopiarConsole" => Some(self.btnCopiarConsole),
            "btnCopiarCodigo" => Some(self.btnCopiarCodigo),
            "btnWsLimpar" => Some(self.btnWsLimpar),
            "btnWsEnviar" => Some(self.btnWsEnviar),
            "btnNovaVarPasta" => Some(self.btnNovaVarPasta),
            "btnExcluirVarPasta" => Some(self.btnExcluirVarPasta),
            "btnLigarScriptsPasta" => Some(self.btnLigarScriptsPasta),
            "btnRodarRunner" => Some(self.btnRodarRunner),
            "btnRelatorio" => Some(self.btnRelatorio),
            "btnNovoAmbiente" => Some(self.btnNovoAmbiente),
            "btnExcluirAmbiente" => Some(self.btnExcluirAmbiente),
            "btnNovaVarAmbiente" => Some(self.btnNovaVarAmbiente),
            "btnExcluirVarAmbiente" => Some(self.btnExcluirVarAmbiente),
            "btnNovaVarGlobais" => Some(self.btnNovaVarGlobais),
            "btnExcluirVarGlobais" => Some(self.btnExcluirVarGlobais),
            "btnLimparHistorico" => Some(self.btnLimparHistorico),
            "btnLimparCookies" => Some(self.btnLimparCookies),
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
            "chkRedirecionar" => Some(self.chkRedirecionar),
            "chkTlsInseguro" => Some(self.chkTlsInseguro),
            "chkCookies" => Some(self.chkCookies),
            "chkVarTextoPasta" => Some(self.chkVarTextoPasta),
            "chkProducao" => Some(self.chkProducao),
            "chkVarTextoAmbiente" => Some(self.chkVarTextoAmbiente),
            "chkVarTextoGlobais" => Some(self.chkVarTextoGlobais),
            "chkMcp" => Some(self.chkMcp),
            _ => None,
        }
    }

    /// O CheckBox que disparou o evento (`None` se o `sender` não é um CheckBox deste form).
    pub fn sender_as_check_box(&self, ui: &Ui, sender: ComponentId) -> Option<CheckBox> {
        self.find_check_box(ui.name(sender)?)
    }

    /// O ClientDataSet deste form com o nome (`None` se não há um ClientDataSet com ele).
    pub fn find_client_data_set(&self, name: &str) -> Option<ClientDataSet> {
        match name {
            "cdsVarGlobais" => Some(self.cdsVarGlobais),
            "cdsVarAmbiente" => Some(self.cdsVarAmbiente),
            "cdsVarPasta" => Some(self.cdsVarPasta),
            _ => None,
        }
    }

    /// O ClientDataSet que disparou o evento (`None` se o `sender` não é um ClientDataSet deste form).
    pub fn sender_as_client_data_set(&self, ui: &Ui, sender: ComponentId) -> Option<ClientDataSet> {
        self.find_client_data_set(ui.name(sender)?)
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

    /// O CodeEditor deste form com o nome (`None` se não há um CodeEditor com ele).
    pub fn find_code_editor(&self, name: &str) -> Option<CodeEditor> {
        match name {
            "memCurl" => Some(self.memCurl),
            "memParams" => Some(self.memParams),
            "memHeaders" => Some(self.memHeaders),
            "memGraphqlVariaveis" => Some(self.memGraphqlVariaveis),
            "memCorpo" => Some(self.memCorpo),
            "memTestes" => Some(self.memTestes),
            "memPre" => Some(self.memPre),
            "memPos" => Some(self.memPos),
            "memResposta" => Some(self.memResposta),
            "memCodigoGerado" => Some(self.memCodigoGerado),
            "memHeadersPasta" => Some(self.memHeadersPasta),
            "memVariaveisPasta" => Some(self.memVariaveisPasta),
            "memPrePasta" => Some(self.memPrePasta),
            "memPosPasta" => Some(self.memPosPasta),
            "memRelatorio" => Some(self.memRelatorio),
            "memRunner" => Some(self.memRunner),
            "memVariaveisAmbiente" => Some(self.memVariaveisAmbiente),
            "memGlobais" => Some(self.memGlobais),
            _ => None,
        }
    }

    /// O CodeEditor que disparou o evento (`None` se o `sender` não é um CodeEditor deste form).
    pub fn sender_as_code_editor(&self, ui: &Ui, sender: ComponentId) -> Option<CodeEditor> {
        self.find_code_editor(ui.name(sender)?)
    }

    /// O ComboBox deste form com o nome (`None` se não há um ComboBox com ele).
    pub fn find_combo_box(&self, name: &str) -> Option<ComboBox> {
        match name {
            "cmbAmbiente" => Some(self.cmbAmbiente),
            "cmbAmbienteReq" => Some(self.cmbAmbienteReq),
            "cmbMetodo" => Some(self.cmbMetodo),
            "cmbAuth" => Some(self.cmbAuth),
            "cmbApiKeyOnde" => Some(self.cmbApiKeyOnde),
            "cmbCorpo" => Some(self.cmbCorpo),
            "cmbExemplo" => Some(self.cmbExemplo),
            "cmbVisao" => Some(self.cmbVisao),
            "cmbCodigo" => Some(self.cmbCodigo),
            "cmbAmbientePasta" => Some(self.cmbAmbientePasta),
            "cmbAuthPasta" => Some(self.cmbAuthPasta),
            "cmbApiKeyOndePasta" => Some(self.cmbApiKeyOndePasta),
            "cmbVarPastaAmbiente" => Some(self.cmbVarPastaAmbiente),
            "cmbExemploPasta" => Some(self.cmbExemploPasta),
            "cmbRunnerPasso" => Some(self.cmbRunnerPasso),
            "cmbAmbienteEditar" => Some(self.cmbAmbienteEditar),
            _ => None,
        }
    }

    /// O ComboBox que disparou o evento (`None` se o `sender` não é um ComboBox deste form).
    pub fn sender_as_combo_box(&self, ui: &Ui, sender: ComponentId) -> Option<ComboBox> {
        self.find_combo_box(ui.name(sender)?)
    }

    /// O DataGrid deste form com o nome (`None` se não há um DataGrid com ele).
    pub fn find_data_grid(&self, name: &str) -> Option<DataGrid> {
        match name {
            "grdVarPasta" => Some(self.grdVarPasta),
            "grdVarAmbiente" => Some(self.grdVarAmbiente),
            "grdVarGlobais" => Some(self.grdVarGlobais),
            _ => None,
        }
    }

    /// O DataGrid que disparou o evento (`None` se o `sender` não é um DataGrid deste form).
    pub fn sender_as_data_grid(&self, ui: &Ui, sender: ComponentId) -> Option<DataGrid> {
        self.find_data_grid(ui.name(sender)?)
    }

    /// O DataSource deste form com o nome (`None` se não há um DataSource com ele).
    pub fn find_data_source(&self, name: &str) -> Option<DataSource> {
        match name {
            "dsVarGlobais" => Some(self.dsVarGlobais),
            "dsVarAmbiente" => Some(self.dsVarAmbiente),
            "dsVarPasta" => Some(self.dsVarPasta),
            _ => None,
        }
    }

    /// O DataSource que disparou o evento (`None` se o `sender` não é um DataSource deste form).
    pub fn sender_as_data_source(&self, ui: &Ui, sender: ComponentId) -> Option<DataSource> {
        self.find_data_source(ui.name(sender)?)
    }

    /// O Edit deste form com o nome (`None` se não há um Edit com ele).
    pub fn find_edit(&self, name: &str) -> Option<Edit> {
        match name {
            "edtBusca" => Some(self.edtBusca),
            "edtRenomear" => Some(self.edtRenomear),
            "edtQaCaminho" => Some(self.edtQaCaminho),
            "edtNome" => Some(self.edtNome),
            "edtUrl" => Some(self.edtUrl),
            "edtAuth1" => Some(self.edtAuth1),
            "edtAuth2" => Some(self.edtAuth2),
            "edtOAuthUrl" => Some(self.edtOAuthUrl),
            "edtOAuthId" => Some(self.edtOAuthId),
            "edtOAuthSegredo" => Some(self.edtOAuthSegredo),
            "edtOAuthEscopo" => Some(self.edtOAuthEscopo),
            "edtArquivo" => Some(self.edtArquivo),
            "edtProxy" => Some(self.edtProxy),
            "edtWsMensagem" => Some(self.edtWsMensagem),
            "edtAuthPasta1" => Some(self.edtAuthPasta1),
            "edtAuthPasta2" => Some(self.edtAuthPasta2),
            "edtNomeAmbiente" => Some(self.edtNomeAmbiente),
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
            "estResposta" => Some(self.estResposta),
            _ => None,
        }
    }

    /// O EmptyState que disparou o evento (`None` se o `sender` não é um EmptyState deste form).
    pub fn sender_as_empty_state(&self, ui: &Ui, sender: ComponentId) -> Option<EmptyState> {
        self.find_empty_state(ui.name(sender)?)
    }

    /// O Field deste form com o nome (`None` se não há um Field com ele).
    pub fn find_field(&self, name: &str) -> Option<Field> {
        match name {
            "cdsVarGlobaisId" => Some(self.cdsVarGlobaisId),
            "cdsVarGlobaisChave" => Some(self.cdsVarGlobaisChave),
            "cdsVarGlobaisValor" => Some(self.cdsVarGlobaisValor),
            "cdsVarGlobaisDescricao" => Some(self.cdsVarGlobaisDescricao),
            "cdsVarGlobaisSecreto" => Some(self.cdsVarGlobaisSecreto),
            "cdsVarAmbienteId" => Some(self.cdsVarAmbienteId),
            "cdsVarAmbienteChave" => Some(self.cdsVarAmbienteChave),
            "cdsVarAmbienteValor" => Some(self.cdsVarAmbienteValor),
            "cdsVarAmbienteDescricao" => Some(self.cdsVarAmbienteDescricao),
            "cdsVarAmbienteSecreto" => Some(self.cdsVarAmbienteSecreto),
            "cdsVarPastaId" => Some(self.cdsVarPastaId),
            "cdsVarPastaChave" => Some(self.cdsVarPastaChave),
            "cdsVarPastaValor" => Some(self.cdsVarPastaValor),
            "cdsVarPastaDescricao" => Some(self.cdsVarPastaDescricao),
            "cdsVarPastaSecreto" => Some(self.cdsVarPastaSecreto),
            _ => None,
        }
    }

    /// O Field que disparou o evento (`None` se o `sender` não é um Field deste form).
    pub fn sender_as_field(&self, ui: &Ui, sender: ComponentId) -> Option<Field> {
        self.find_field(ui.name(sender)?)
    }

    /// O FlowLayout deste form com o nome (`None` se não há um FlowLayout com ele).
    pub fn find_flow_layout(&self, name: &str) -> Option<FlowLayout> {
        match name {
            "pnlAcoesColecao" => Some(self.pnlAcoesColecao),
            "pnlAuth" => Some(self.pnlAuth),
            "pnlScriptsTopo" => Some(self.pnlScriptsTopo),
            "pnlRedirecionar" => Some(self.pnlRedirecionar),
            "pnlOpcoesCaixas" => Some(self.pnlOpcoesCaixas),
            "pnlRepetir" => Some(self.pnlRepetir),
            "pnlPastaAmbiente" => Some(self.pnlPastaAmbiente),
            "pnlAuthPastaTipo" => Some(self.pnlAuthPastaTipo),
            "pnlVarPastaTopo" => Some(self.pnlVarPastaTopo),
            "pnlVarPastaAcoes" => Some(self.pnlVarPastaAcoes),
            "pnlScriptsTopoPasta" => Some(self.pnlScriptsTopoPasta),
            "pnlAmbientesTopo" => Some(self.pnlAmbientesTopo),
            "pnlVarAmbienteAcoes" => Some(self.pnlVarAmbienteAcoes),
            "pnlVarGlobaisAcoes" => Some(self.pnlVarGlobaisAcoes),
            "pnlResumo" => Some(self.pnlResumo),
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
            "grdOAuth" => Some(self.grdOAuth),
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
            "imgResposta" => Some(self.imgResposta),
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
            "lblColecaoAviso" => Some(self.lblColecaoAviso),
            "lblConfirma" => Some(self.lblConfirma),
            "lblCurl" => Some(self.lblCurl),
            "lblFaixaProd" => Some(self.lblFaixaProd),
            "lblAviso" => Some(self.lblAviso),
            "lblAuth1" => Some(self.lblAuth1),
            "lblAuth2" => Some(self.lblAuth2),
            "lblAuthHerdada" => Some(self.lblAuthHerdada),
            "lblGraphqlVars" => Some(self.lblGraphqlVars),
            "lblTestes" => Some(self.lblTestes),
            "lblScriptsAviso" => Some(self.lblScriptsAviso),
            "lblTimeout" => Some(self.lblTimeout),
            "lblMaxRedir" => Some(self.lblMaxRedir),
            "lblProxy" => Some(self.lblProxy),
            "lblRepetir" => Some(self.lblRepetir),
            "lblStatus" => Some(self.lblStatus),
            "lblConsole" => Some(self.lblConsole),
            "lblCodigo" => Some(self.lblCodigo),
            "lblPastaAmbiente" => Some(self.lblPastaAmbiente),
            "lblAuthPasta1" => Some(self.lblAuthPasta1),
            "lblAuthPasta2" => Some(self.lblAuthPasta2),
            "lblAuthPastaDica" => Some(self.lblAuthPastaDica),
            "lblVarPastaAmbiente" => Some(self.lblVarPastaAmbiente),
            "lblVarDicaPasta" => Some(self.lblVarDicaPasta),
            "lblScriptsAvisoPasta" => Some(self.lblScriptsAvisoPasta),
            "lblRunner" => Some(self.lblRunner),
            "lblRunnerAviso" => Some(self.lblRunnerAviso),
            "lblVarDicaAmbiente" => Some(self.lblVarDicaAmbiente),
            "lblVarDicaGlobais" => Some(self.lblVarDicaGlobais),
            "lblHistorico" => Some(self.lblHistorico),
            "lblCookies" => Some(self.lblCookies),
            "lblResumoRaizTitulo" => Some(self.lblResumoRaizTitulo),
            "lblResumoRaiz" => Some(self.lblResumoRaiz),
            "lblResumoPastasTitulo" => Some(self.lblResumoPastasTitulo),
            "lblResumoPastas" => Some(self.lblResumoPastas),
            "lblResumoRequisicoesTitulo" => Some(self.lblResumoRequisicoesTitulo),
            "lblResumoRequisicoes" => Some(self.lblResumoRequisicoes),
            "lblResumoAmbientesTitulo" => Some(self.lblResumoAmbientesTitulo),
            "lblResumoAmbientes" => Some(self.lblResumoAmbientes),
            "lblResumoHistoricoTitulo" => Some(self.lblResumoHistoricoTitulo),
            "lblResumoHistorico" => Some(self.lblResumoHistorico),
            "lblResumoAmbiente" => Some(self.lblResumoAmbiente),
            "lblMcpInfo" => Some(self.lblMcpInfo),
            "lblMcpRegistroTitulo" => Some(self.lblMcpRegistroTitulo),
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
            "lstHistorico" => Some(self.lstHistorico),
            _ => None,
        }
    }

    /// O ListBox que disparou o evento (`None` se o `sender` não é um ListBox deste form).
    pub fn sender_as_list_box(&self, ui: &Ui, sender: ComponentId) -> Option<ListBox> {
        self.find_list_box(ui.name(sender)?)
    }

    /// O Memo deste form com o nome (`None` se não há um Memo com ele).
    pub fn find_memo(&self, name: &str) -> Option<Memo> {
        match name {
            "memHeadersResposta" => Some(self.memHeadersResposta),
            "memConsole" => Some(self.memConsole),
            "memCookies" => Some(self.memCookies),
            "memMcpRegistro" => Some(self.memMcpRegistro),
            _ => None,
        }
    }

    /// O Memo que disparou o evento (`None` se o `sender` não é um Memo deste form).
    pub fn sender_as_memo(&self, ui: &Ui, sender: ComponentId) -> Option<Memo> {
        self.find_memo(ui.name(sender)?)
    }

    /// O MenuItem deste form com o nome (`None` se não há um MenuItem com ele).
    pub fn find_menu_item(&self, name: &str) -> Option<MenuItem> {
        match name {
            "mniRenomear" => Some(self.mniRenomear),
            "mniDuplicar" => Some(self.mniDuplicar),
            "mniCopiarCurl" => Some(self.mniCopiarCurl),
            "mniSep1" => Some(self.mniSep1),
            "mniMoverCima" => Some(self.mniMoverCima),
            "mniMoverBaixo" => Some(self.mniMoverBaixo),
            "mniMoverFora" => Some(self.mniMoverFora),
            "mniSep2" => Some(self.mniSep2),
            "mniExcluir" => Some(self.mniExcluir),
            _ => None,
        }
    }

    /// O MenuItem que disparou o evento (`None` se o `sender` não é um MenuItem deste form).
    pub fn sender_as_menu_item(&self, ui: &Ui, sender: ComponentId) -> Option<MenuItem> {
        self.find_menu_item(ui.name(sender)?)
    }

    /// O NumberBox deste form com o nome (`None` se não há um NumberBox com ele).
    pub fn find_number_box(&self, name: &str) -> Option<NumberBox> {
        match name {
            "nbxTimeout" => Some(self.nbxTimeout),
            "nbxMaxRedir" => Some(self.nbxMaxRedir),
            "nbxIntervalo" => Some(self.nbxIntervalo),
            _ => None,
        }
    }

    /// O NumberBox que disparou o evento (`None` se o `sender` não é um NumberBox deste form).
    pub fn sender_as_number_box(&self, ui: &Ui, sender: ComponentId) -> Option<NumberBox> {
        self.find_number_box(ui.name(sender)?)
    }

    /// O OpenDialog deste form com o nome (`None` se não há um OpenDialog com ele).
    pub fn find_open_dialog(&self, name: &str) -> Option<OpenDialog> {
        match name {
            "dlgImportar" => Some(self.dlgImportar),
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
            "pnlColecao" => Some(self.pnlColecao),
            "pnlAmbiente" => Some(self.pnlAmbiente),
            "pnlRenomear" => Some(self.pnlRenomear),
            "pnlEditor" => Some(self.pnlEditor),
            "pnlConfirma" => Some(self.pnlConfirma),
            "pnlCurl" => Some(self.pnlCurl),
            "pnlCurlTopo" => Some(self.pnlCurlTopo),
            "pnlNome" => Some(self.pnlNome),
            "pnlRequisicao" => Some(self.pnlRequisicao),
            "pnlFaixaProd" => Some(self.pnlFaixaProd),
            "pnlUrl" => Some(self.pnlUrl),
            "pnlAuth1" => Some(self.pnlAuth1),
            "pnlAuth2" => Some(self.pnlAuth2),
            "pnlOAuth2" => Some(self.pnlOAuth2),
            "pnlOAuthUrl" => Some(self.pnlOAuthUrl),
            "pnlCorpoTipo" => Some(self.pnlCorpoTipo),
            "pnlGraphqlVars" => Some(self.pnlGraphqlVars),
            "pnlTimeout" => Some(self.pnlTimeout),
            "pnlProxy" => Some(self.pnlProxy),
            "pnlResposta" => Some(self.pnlResposta),
            "pnlStatus" => Some(self.pnlStatus),
            "pnlConsoleTopo" => Some(self.pnlConsoleTopo),
            "pnlCodigoTopo" => Some(self.pnlCodigoTopo),
            "pnlWs" => Some(self.pnlWs),
            "pnlPasta" => Some(self.pnlPasta),
            "pnlAuthPasta1" => Some(self.pnlAuthPasta1),
            "pnlAuthPasta2" => Some(self.pnlAuthPasta2),
            "pnlRunner" => Some(self.pnlRunner),
            "pnlRunnerTopo" => Some(self.pnlRunnerTopo),
            "pnlWorkspace" => Some(self.pnlWorkspace),
            "pnlHistoricoTopo" => Some(self.pnlHistoricoTopo),
            "pnlCookiesTopo" => Some(self.pnlCookiesTopo),
            "pnlResumoRaiz" => Some(self.pnlResumoRaiz),
            "pnlResumoPastas" => Some(self.pnlResumoPastas),
            "pnlResumoRequisicoes" => Some(self.pnlResumoRequisicoes),
            "pnlResumoAmbientes" => Some(self.pnlResumoAmbientes),
            "pnlResumoHistorico" => Some(self.pnlResumoHistorico),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }

    /// O PopupMenu deste form com o nome (`None` se não há um PopupMenu com ele).
    pub fn find_popup_menu(&self, name: &str) -> Option<PopupMenu> {
        match name {
            "mnuItem" => Some(self.mnuItem),
            _ => None,
        }
    }

    /// O PopupMenu que disparou o evento (`None` se o `sender` não é um PopupMenu deste form).
    pub fn sender_as_popup_menu(&self, ui: &Ui, sender: ComponentId) -> Option<PopupMenu> {
        self.find_popup_menu(ui.name(sender)?)
    }

    /// O SaveDialog deste form com o nome (`None` se não há um SaveDialog com ele).
    pub fn find_save_dialog(&self, name: &str) -> Option<SaveDialog> {
        match name {
            "dlgExportar" => Some(self.dlgExportar),
            "dlgSalvarResposta" => Some(self.dlgSalvarResposta),
            "dlgRelatorio" => Some(self.dlgRelatorio),
            "dlgBaixar" => Some(self.dlgBaixar),
            _ => None,
        }
    }

    /// O SaveDialog que disparou o evento (`None` se o `sender` não é um SaveDialog deste form).
    pub fn sender_as_save_dialog(&self, ui: &Ui, sender: ComponentId) -> Option<SaveDialog> {
        self.find_save_dialog(ui.name(sender)?)
    }

    /// O Splitter deste form com o nome (`None` se não há um Splitter com ele).
    pub fn find_splitter(&self, name: &str) -> Option<Splitter> {
        match name {
            "splColecao" => Some(self.splColecao),
            "splResposta" => Some(self.splResposta),
            _ => None,
        }
    }

    /// O Splitter que disparou o evento (`None` se o `sender` não é um Splitter deste form).
    pub fn sender_as_splitter(&self, ui: &Ui, sender: ComponentId) -> Option<Splitter> {
        self.find_splitter(ui.name(sender)?)
    }

    /// O TabControl deste form com o nome (`None` se não há um TabControl com ele).
    pub fn find_tab_control(&self, name: &str) -> Option<TabControl> {
        match name {
            "tabRequisicao" => Some(self.tabRequisicao),
            "tabScriptsFase" => Some(self.tabScriptsFase),
            "tabResposta" => Some(self.tabResposta),
            "tabPasta" => Some(self.tabPasta),
            "tabScriptsFasePasta" => Some(self.tabScriptsFasePasta),
            "tabWorkspace" => Some(self.tabWorkspace),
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
            "tabParams" => Some(self.tabParams),
            "tabHeaders" => Some(self.tabHeaders),
            "tabAuth" => Some(self.tabAuth),
            "tabBody" => Some(self.tabBody),
            "tabTestes" => Some(self.tabTestes),
            "tabScripts" => Some(self.tabScripts),
            "tabPre" => Some(self.tabPre),
            "tabPos" => Some(self.tabPos),
            "tabOpcoes" => Some(self.tabOpcoes),
            "tabCorpoResposta" => Some(self.tabCorpoResposta),
            "tabHeadersResposta" => Some(self.tabHeadersResposta),
            "tabConsole" => Some(self.tabConsole),
            "tabCodigo" => Some(self.tabCodigo),
            "tabAuthPasta" => Some(self.tabAuthPasta),
            "tabHeadersPasta" => Some(self.tabHeadersPasta),
            "tabVariaveisPasta" => Some(self.tabVariaveisPasta),
            "tabScriptsPasta" => Some(self.tabScriptsPasta),
            "tabPrePasta" => Some(self.tabPrePasta),
            "tabPosPasta" => Some(self.tabPosPasta),
            "tabRunnerPasta" => Some(self.tabRunnerPasta),
            "tabAmbientes" => Some(self.tabAmbientes),
            "tabGlobais" => Some(self.tabGlobais),
            "tabHistorico" => Some(self.tabHistorico),
            "tabCookies" => Some(self.tabCookies),
            "tabRunnerWorkspace" => Some(self.tabRunnerWorkspace),
            "tabResumo" => Some(self.tabResumo),
            "tabAssistente" => Some(self.tabAssistente),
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
            "tmrWs" => Some(self.tmrWs),
            "tmrGravar" => Some(self.tmrGravar),
            "tmrRunner" => Some(self.tmrRunner),
            "tmrBaixar" => Some(self.tmrBaixar),
            "tmrRepetir" => Some(self.tmrRepetir),
            "tmrMcp" => Some(self.tmrMcp),
            _ => None,
        }
    }

    /// O Timer que disparou o evento (`None` se o `sender` não é um Timer deste form).
    pub fn sender_as_timer(&self, ui: &Ui, sender: ComponentId) -> Option<Timer> {
        self.find_timer(ui.name(sender)?)
    }

    /// O TreeView deste form com o nome (`None` se não há um TreeView com ele).
    pub fn find_tree_view(&self, name: &str) -> Option<TreeView> {
        match name {
            "trvColecao" => Some(self.trvColecao),
            _ => None,
        }
    }

    /// O TreeView que disparou o evento (`None` se o `sender` não é um TreeView deste form).
    pub fn sender_as_tree_view(&self, ui: &Ui, sender: ComponentId) -> Option<TreeView> {
        self.find_tree_view(ui.name(sender)?)
    }
}
