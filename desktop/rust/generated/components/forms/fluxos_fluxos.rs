
/// O form frmFluxos: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmFluxos {
    pub form: Form,
    pub dlgJson: OpenDialog,
    pub tmrPasso: Timer,
    pub tmrAnim: Timer,
    pub pnlTopo: FlowLayout,
    pub cmbProjeto: ComboBox,
    pub btnNovoProjeto: Button,
    pub btnRenomearProjeto: Button,
    pub btnApagarProjeto: Button,
    pub cmbVisao: ComboBox,
    pub cmbArea: ComboBox,
    pub btnOrganizar: Button,
    pub btnSalvarLayout: Button,
    pub btnEnquadrar: Button,
    pub edtBusca: Edit,
    pub lblZoom: Label,
    pub edtQa: Edit,
    pub lblStatus: Label,
    pub pnlLateral: Panel,
    pub tabLateral: TabControl,
    pub tabDetalhes: TabItem,
    pub scrDetalhes: ScrollBox,
    pub lblTituloAreas: Label,
    pub lblAjudaAreas: Label,
    pub lstTabelas: ListBox,
    pub pnlEnviarArea: FlowLayout,
    pub cmbAreaDestino: ComboBox,
    pub btnEnviarArea: Button,
    pub lblEditarArea: Label,
    pub edtNomeArea: Edit,
    pub pnlAreaCampos: FlowLayout,
    pub edtCorArea: Edit,
    pub cmbAreaMae: ComboBox,
    pub pnlBotoesArea: FlowLayout,
    pub btnNovaArea: Button,
    pub btnSalvarArea: Button,
    pub btnRecolherArea: Button,
    pub btnApagarArea: Button,
    pub lblDetalhe: Label,
    pub lblDetalheInfo: Label,
    pub lstCampos: ListBox,
    pub lblEditarTabela: Label,
    pub edtNomeTabela: Edit,
    pub edtDescTabela: Edit,
    pub lblAjudaCampos: Label,
    pub memCampos: CodeEditor,
    pub lblAjudaIndices: Label,
    pub memIndices: CodeEditor,
    pub pnlBotoesTabela: FlowLayout,
    pub btnNovaTabela: Button,
    pub btnSalvarTabela: Button,
    pub btnApagarTabela: Button,
    pub tabAcoes: TabItem,
    pub scrAcoes: ScrollBox,
    pub lblTituloAcoes: Label,
    pub lstAcoes: ListBox,
    pub lblTituloPasso: Label,
    pub lblPasso: Label,
    pub pnlPasso: FlowLayout,
    pub btnAnterior: Button,
    pub btnProximo: Button,
    pub btnTocar: Button,
    pub btnLimparPasso: Button,
    pub lblLegenda: Label,
    pub lblEditarAcao: Label,
    pub edtNomeAcao: Edit,
    pub lblAjudaOps: Label,
    pub memOperacoes: CodeEditor,
    pub pnlBotoesAcao: FlowLayout,
    pub btnNovaAcao: Button,
    pub btnSalvarAcao: Button,
    pub btnApagarAcao: Button,
    pub lblTituloFluxos: Label,
    pub lstFluxos: ListBox,
    pub edtNomeFluxo: Edit,
    pub lblAjudaPassos: Label,
    pub memPassos: CodeEditor,
    pub pnlBotoesFluxo: FlowLayout,
    pub btnNovoFluxo: Button,
    pub btnSalvarFluxo: Button,
    pub btnApagarFluxo: Button,
    pub tabPropostas: TabItem,
    pub scrPropostas: ScrollBox,
    pub lblAjudaPropostas: Label,
    pub lstPropostas: ListBox,
    pub lblProposta: Label,
    pub memProposta: CodeEditor,
    pub cmbComparar: ComboBox,
    pub lblLegendaProposta: Label,
    pub pnlBotoesProposta: FlowLayout,
    pub btnAceitar: Button,
    pub btnRecusar: Button,
    pub lblNovaProposta: Label,
    pub edtTituloProposta: Edit,
    pub memNovaProposta: CodeEditor,
    pub pnlBotoesNovaProposta: FlowLayout,
    pub btnCriarProposta: Button,
    pub tabImportar: TabItem,
    pub scrImportar: ScrollBox,
    pub lblAjudaImportar: Label,
    pub cmbTipo: ComboBox,
    pub edtHost: Edit,
    pub edtPorta: Edit,
    pub edtBanco: Edit,
    pub edtUsuario: Edit,
    pub edtSenha: Edit,
    pub pnlBotoesImportar: FlowLayout,
    pub btnImportar: Button,
    pub btnExemplo: Button,
    pub lblImportar: Label,
    pub lblTituloJson: Label,
    pub lblAjudaJson: Label,
    pub edtArquivoJson: Edit,
    pub pnlBotoesJson: FlowLayout,
    pub btnEscolherJson: Button,
    pub btnImportarJson: Button,
    pub lblImportarJson: Label,
    pub tabMcp: TabItem,
    pub scrMcp: ScrollBox,
    pub chkMcp: CheckBox,
    pub lblMcp: Label,
    pub memMcpConfig: CodeEditor,
    pub lblTituloAuditoria: Label,
    pub pnlBotoesAuditoria: FlowLayout,
    pub btnAtualizarLog: Button,
    pub lstAuditoria: ListBox,
    pub splLateral: Splitter,
    pub pnlDesenho: Panel,
    pub pnlDepois: Panel,
    pub pnlAntes: Panel,
    pub data: super::fluxos_fluxos::Data,
}

/// Os componentes do frmFluxos sem o estado, para o código fora dos handlers
/// (`FrmFluxos::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmFluxosComponents {
    pub form: Form,
    pub dlgJson: OpenDialog,
    pub tmrPasso: Timer,
    pub tmrAnim: Timer,
    pub pnlTopo: FlowLayout,
    pub cmbProjeto: ComboBox,
    pub btnNovoProjeto: Button,
    pub btnRenomearProjeto: Button,
    pub btnApagarProjeto: Button,
    pub cmbVisao: ComboBox,
    pub cmbArea: ComboBox,
    pub btnOrganizar: Button,
    pub btnSalvarLayout: Button,
    pub btnEnquadrar: Button,
    pub edtBusca: Edit,
    pub lblZoom: Label,
    pub edtQa: Edit,
    pub lblStatus: Label,
    pub pnlLateral: Panel,
    pub tabLateral: TabControl,
    pub tabDetalhes: TabItem,
    pub scrDetalhes: ScrollBox,
    pub lblTituloAreas: Label,
    pub lblAjudaAreas: Label,
    pub lstTabelas: ListBox,
    pub pnlEnviarArea: FlowLayout,
    pub cmbAreaDestino: ComboBox,
    pub btnEnviarArea: Button,
    pub lblEditarArea: Label,
    pub edtNomeArea: Edit,
    pub pnlAreaCampos: FlowLayout,
    pub edtCorArea: Edit,
    pub cmbAreaMae: ComboBox,
    pub pnlBotoesArea: FlowLayout,
    pub btnNovaArea: Button,
    pub btnSalvarArea: Button,
    pub btnRecolherArea: Button,
    pub btnApagarArea: Button,
    pub lblDetalhe: Label,
    pub lblDetalheInfo: Label,
    pub lstCampos: ListBox,
    pub lblEditarTabela: Label,
    pub edtNomeTabela: Edit,
    pub edtDescTabela: Edit,
    pub lblAjudaCampos: Label,
    pub memCampos: CodeEditor,
    pub lblAjudaIndices: Label,
    pub memIndices: CodeEditor,
    pub pnlBotoesTabela: FlowLayout,
    pub btnNovaTabela: Button,
    pub btnSalvarTabela: Button,
    pub btnApagarTabela: Button,
    pub tabAcoes: TabItem,
    pub scrAcoes: ScrollBox,
    pub lblTituloAcoes: Label,
    pub lstAcoes: ListBox,
    pub lblTituloPasso: Label,
    pub lblPasso: Label,
    pub pnlPasso: FlowLayout,
    pub btnAnterior: Button,
    pub btnProximo: Button,
    pub btnTocar: Button,
    pub btnLimparPasso: Button,
    pub lblLegenda: Label,
    pub lblEditarAcao: Label,
    pub edtNomeAcao: Edit,
    pub lblAjudaOps: Label,
    pub memOperacoes: CodeEditor,
    pub pnlBotoesAcao: FlowLayout,
    pub btnNovaAcao: Button,
    pub btnSalvarAcao: Button,
    pub btnApagarAcao: Button,
    pub lblTituloFluxos: Label,
    pub lstFluxos: ListBox,
    pub edtNomeFluxo: Edit,
    pub lblAjudaPassos: Label,
    pub memPassos: CodeEditor,
    pub pnlBotoesFluxo: FlowLayout,
    pub btnNovoFluxo: Button,
    pub btnSalvarFluxo: Button,
    pub btnApagarFluxo: Button,
    pub tabPropostas: TabItem,
    pub scrPropostas: ScrollBox,
    pub lblAjudaPropostas: Label,
    pub lstPropostas: ListBox,
    pub lblProposta: Label,
    pub memProposta: CodeEditor,
    pub cmbComparar: ComboBox,
    pub lblLegendaProposta: Label,
    pub pnlBotoesProposta: FlowLayout,
    pub btnAceitar: Button,
    pub btnRecusar: Button,
    pub lblNovaProposta: Label,
    pub edtTituloProposta: Edit,
    pub memNovaProposta: CodeEditor,
    pub pnlBotoesNovaProposta: FlowLayout,
    pub btnCriarProposta: Button,
    pub tabImportar: TabItem,
    pub scrImportar: ScrollBox,
    pub lblAjudaImportar: Label,
    pub cmbTipo: ComboBox,
    pub edtHost: Edit,
    pub edtPorta: Edit,
    pub edtBanco: Edit,
    pub edtUsuario: Edit,
    pub edtSenha: Edit,
    pub pnlBotoesImportar: FlowLayout,
    pub btnImportar: Button,
    pub btnExemplo: Button,
    pub lblImportar: Label,
    pub lblTituloJson: Label,
    pub lblAjudaJson: Label,
    pub edtArquivoJson: Edit,
    pub pnlBotoesJson: FlowLayout,
    pub btnEscolherJson: Button,
    pub btnImportarJson: Button,
    pub lblImportarJson: Label,
    pub tabMcp: TabItem,
    pub scrMcp: ScrollBox,
    pub chkMcp: CheckBox,
    pub lblMcp: Label,
    pub memMcpConfig: CodeEditor,
    pub lblTituloAuditoria: Label,
    pub pnlBotoesAuditoria: FlowLayout,
    pub btnAtualizarLog: Button,
    pub lstAuditoria: ListBox,
    pub splLateral: Splitter,
    pub pnlDesenho: Panel,
    pub pnlDepois: Panel,
    pub pnlAntes: Panel,
}

impl std::ops::Deref for FrmFluxos {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmFluxos {
    /// Monta a instância de um frmFluxos recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            dlgJson: OpenDialog { id: handles::resolve(ui, root, "dlgJson", "OpenDialog", &mut problems) },
            tmrPasso: Timer { id: handles::resolve(ui, root, "tmrPasso", "Timer", &mut problems) },
            tmrAnim: Timer { id: handles::resolve(ui, root, "tmrAnim", "Timer", &mut problems) },
            pnlTopo: FlowLayout { id: handles::resolve(ui, root, "pnlTopo", "FlowLayout", &mut problems) },
            cmbProjeto: ComboBox { id: handles::resolve(ui, root, "cmbProjeto", "ComboBox", &mut problems) },
            btnNovoProjeto: Button { id: handles::resolve(ui, root, "btnNovoProjeto", "Button", &mut problems) },
            btnRenomearProjeto: Button { id: handles::resolve(ui, root, "btnRenomearProjeto", "Button", &mut problems) },
            btnApagarProjeto: Button { id: handles::resolve(ui, root, "btnApagarProjeto", "Button", &mut problems) },
            cmbVisao: ComboBox { id: handles::resolve(ui, root, "cmbVisao", "ComboBox", &mut problems) },
            cmbArea: ComboBox { id: handles::resolve(ui, root, "cmbArea", "ComboBox", &mut problems) },
            btnOrganizar: Button { id: handles::resolve(ui, root, "btnOrganizar", "Button", &mut problems) },
            btnSalvarLayout: Button { id: handles::resolve(ui, root, "btnSalvarLayout", "Button", &mut problems) },
            btnEnquadrar: Button { id: handles::resolve(ui, root, "btnEnquadrar", "Button", &mut problems) },
            edtBusca: Edit { id: handles::resolve(ui, root, "edtBusca", "Edit", &mut problems) },
            lblZoom: Label { id: handles::resolve(ui, root, "lblZoom", "Label", &mut problems) },
            edtQa: Edit { id: handles::resolve(ui, root, "edtQa", "Edit", &mut problems) },
            lblStatus: Label { id: handles::resolve(ui, root, "lblStatus", "Label", &mut problems) },
            pnlLateral: Panel { id: handles::resolve(ui, root, "pnlLateral", "Panel", &mut problems) },
            tabLateral: TabControl { id: handles::resolve(ui, root, "tabLateral", "TabControl", &mut problems) },
            tabDetalhes: TabItem { id: handles::resolve(ui, root, "tabDetalhes", "TabItem", &mut problems) },
            scrDetalhes: ScrollBox { id: handles::resolve(ui, root, "scrDetalhes", "ScrollBox", &mut problems) },
            lblTituloAreas: Label { id: handles::resolve(ui, root, "lblTituloAreas", "Label", &mut problems) },
            lblAjudaAreas: Label { id: handles::resolve(ui, root, "lblAjudaAreas", "Label", &mut problems) },
            lstTabelas: ListBox { id: handles::resolve(ui, root, "lstTabelas", "ListBox", &mut problems) },
            pnlEnviarArea: FlowLayout { id: handles::resolve(ui, root, "pnlEnviarArea", "FlowLayout", &mut problems) },
            cmbAreaDestino: ComboBox { id: handles::resolve(ui, root, "cmbAreaDestino", "ComboBox", &mut problems) },
            btnEnviarArea: Button { id: handles::resolve(ui, root, "btnEnviarArea", "Button", &mut problems) },
            lblEditarArea: Label { id: handles::resolve(ui, root, "lblEditarArea", "Label", &mut problems) },
            edtNomeArea: Edit { id: handles::resolve(ui, root, "edtNomeArea", "Edit", &mut problems) },
            pnlAreaCampos: FlowLayout { id: handles::resolve(ui, root, "pnlAreaCampos", "FlowLayout", &mut problems) },
            edtCorArea: Edit { id: handles::resolve(ui, root, "edtCorArea", "Edit", &mut problems) },
            cmbAreaMae: ComboBox { id: handles::resolve(ui, root, "cmbAreaMae", "ComboBox", &mut problems) },
            pnlBotoesArea: FlowLayout { id: handles::resolve(ui, root, "pnlBotoesArea", "FlowLayout", &mut problems) },
            btnNovaArea: Button { id: handles::resolve(ui, root, "btnNovaArea", "Button", &mut problems) },
            btnSalvarArea: Button { id: handles::resolve(ui, root, "btnSalvarArea", "Button", &mut problems) },
            btnRecolherArea: Button { id: handles::resolve(ui, root, "btnRecolherArea", "Button", &mut problems) },
            btnApagarArea: Button { id: handles::resolve(ui, root, "btnApagarArea", "Button", &mut problems) },
            lblDetalhe: Label { id: handles::resolve(ui, root, "lblDetalhe", "Label", &mut problems) },
            lblDetalheInfo: Label { id: handles::resolve(ui, root, "lblDetalheInfo", "Label", &mut problems) },
            lstCampos: ListBox { id: handles::resolve(ui, root, "lstCampos", "ListBox", &mut problems) },
            lblEditarTabela: Label { id: handles::resolve(ui, root, "lblEditarTabela", "Label", &mut problems) },
            edtNomeTabela: Edit { id: handles::resolve(ui, root, "edtNomeTabela", "Edit", &mut problems) },
            edtDescTabela: Edit { id: handles::resolve(ui, root, "edtDescTabela", "Edit", &mut problems) },
            lblAjudaCampos: Label { id: handles::resolve(ui, root, "lblAjudaCampos", "Label", &mut problems) },
            memCampos: CodeEditor { id: handles::resolve(ui, root, "memCampos", "CodeEditor", &mut problems) },
            lblAjudaIndices: Label { id: handles::resolve(ui, root, "lblAjudaIndices", "Label", &mut problems) },
            memIndices: CodeEditor { id: handles::resolve(ui, root, "memIndices", "CodeEditor", &mut problems) },
            pnlBotoesTabela: FlowLayout { id: handles::resolve(ui, root, "pnlBotoesTabela", "FlowLayout", &mut problems) },
            btnNovaTabela: Button { id: handles::resolve(ui, root, "btnNovaTabela", "Button", &mut problems) },
            btnSalvarTabela: Button { id: handles::resolve(ui, root, "btnSalvarTabela", "Button", &mut problems) },
            btnApagarTabela: Button { id: handles::resolve(ui, root, "btnApagarTabela", "Button", &mut problems) },
            tabAcoes: TabItem { id: handles::resolve(ui, root, "tabAcoes", "TabItem", &mut problems) },
            scrAcoes: ScrollBox { id: handles::resolve(ui, root, "scrAcoes", "ScrollBox", &mut problems) },
            lblTituloAcoes: Label { id: handles::resolve(ui, root, "lblTituloAcoes", "Label", &mut problems) },
            lstAcoes: ListBox { id: handles::resolve(ui, root, "lstAcoes", "ListBox", &mut problems) },
            lblTituloPasso: Label { id: handles::resolve(ui, root, "lblTituloPasso", "Label", &mut problems) },
            lblPasso: Label { id: handles::resolve(ui, root, "lblPasso", "Label", &mut problems) },
            pnlPasso: FlowLayout { id: handles::resolve(ui, root, "pnlPasso", "FlowLayout", &mut problems) },
            btnAnterior: Button { id: handles::resolve(ui, root, "btnAnterior", "Button", &mut problems) },
            btnProximo: Button { id: handles::resolve(ui, root, "btnProximo", "Button", &mut problems) },
            btnTocar: Button { id: handles::resolve(ui, root, "btnTocar", "Button", &mut problems) },
            btnLimparPasso: Button { id: handles::resolve(ui, root, "btnLimparPasso", "Button", &mut problems) },
            lblLegenda: Label { id: handles::resolve(ui, root, "lblLegenda", "Label", &mut problems) },
            lblEditarAcao: Label { id: handles::resolve(ui, root, "lblEditarAcao", "Label", &mut problems) },
            edtNomeAcao: Edit { id: handles::resolve(ui, root, "edtNomeAcao", "Edit", &mut problems) },
            lblAjudaOps: Label { id: handles::resolve(ui, root, "lblAjudaOps", "Label", &mut problems) },
            memOperacoes: CodeEditor { id: handles::resolve(ui, root, "memOperacoes", "CodeEditor", &mut problems) },
            pnlBotoesAcao: FlowLayout { id: handles::resolve(ui, root, "pnlBotoesAcao", "FlowLayout", &mut problems) },
            btnNovaAcao: Button { id: handles::resolve(ui, root, "btnNovaAcao", "Button", &mut problems) },
            btnSalvarAcao: Button { id: handles::resolve(ui, root, "btnSalvarAcao", "Button", &mut problems) },
            btnApagarAcao: Button { id: handles::resolve(ui, root, "btnApagarAcao", "Button", &mut problems) },
            lblTituloFluxos: Label { id: handles::resolve(ui, root, "lblTituloFluxos", "Label", &mut problems) },
            lstFluxos: ListBox { id: handles::resolve(ui, root, "lstFluxos", "ListBox", &mut problems) },
            edtNomeFluxo: Edit { id: handles::resolve(ui, root, "edtNomeFluxo", "Edit", &mut problems) },
            lblAjudaPassos: Label { id: handles::resolve(ui, root, "lblAjudaPassos", "Label", &mut problems) },
            memPassos: CodeEditor { id: handles::resolve(ui, root, "memPassos", "CodeEditor", &mut problems) },
            pnlBotoesFluxo: FlowLayout { id: handles::resolve(ui, root, "pnlBotoesFluxo", "FlowLayout", &mut problems) },
            btnNovoFluxo: Button { id: handles::resolve(ui, root, "btnNovoFluxo", "Button", &mut problems) },
            btnSalvarFluxo: Button { id: handles::resolve(ui, root, "btnSalvarFluxo", "Button", &mut problems) },
            btnApagarFluxo: Button { id: handles::resolve(ui, root, "btnApagarFluxo", "Button", &mut problems) },
            tabPropostas: TabItem { id: handles::resolve(ui, root, "tabPropostas", "TabItem", &mut problems) },
            scrPropostas: ScrollBox { id: handles::resolve(ui, root, "scrPropostas", "ScrollBox", &mut problems) },
            lblAjudaPropostas: Label { id: handles::resolve(ui, root, "lblAjudaPropostas", "Label", &mut problems) },
            lstPropostas: ListBox { id: handles::resolve(ui, root, "lstPropostas", "ListBox", &mut problems) },
            lblProposta: Label { id: handles::resolve(ui, root, "lblProposta", "Label", &mut problems) },
            memProposta: CodeEditor { id: handles::resolve(ui, root, "memProposta", "CodeEditor", &mut problems) },
            cmbComparar: ComboBox { id: handles::resolve(ui, root, "cmbComparar", "ComboBox", &mut problems) },
            lblLegendaProposta: Label { id: handles::resolve(ui, root, "lblLegendaProposta", "Label", &mut problems) },
            pnlBotoesProposta: FlowLayout { id: handles::resolve(ui, root, "pnlBotoesProposta", "FlowLayout", &mut problems) },
            btnAceitar: Button { id: handles::resolve(ui, root, "btnAceitar", "Button", &mut problems) },
            btnRecusar: Button { id: handles::resolve(ui, root, "btnRecusar", "Button", &mut problems) },
            lblNovaProposta: Label { id: handles::resolve(ui, root, "lblNovaProposta", "Label", &mut problems) },
            edtTituloProposta: Edit { id: handles::resolve(ui, root, "edtTituloProposta", "Edit", &mut problems) },
            memNovaProposta: CodeEditor { id: handles::resolve(ui, root, "memNovaProposta", "CodeEditor", &mut problems) },
            pnlBotoesNovaProposta: FlowLayout { id: handles::resolve(ui, root, "pnlBotoesNovaProposta", "FlowLayout", &mut problems) },
            btnCriarProposta: Button { id: handles::resolve(ui, root, "btnCriarProposta", "Button", &mut problems) },
            tabImportar: TabItem { id: handles::resolve(ui, root, "tabImportar", "TabItem", &mut problems) },
            scrImportar: ScrollBox { id: handles::resolve(ui, root, "scrImportar", "ScrollBox", &mut problems) },
            lblAjudaImportar: Label { id: handles::resolve(ui, root, "lblAjudaImportar", "Label", &mut problems) },
            cmbTipo: ComboBox { id: handles::resolve(ui, root, "cmbTipo", "ComboBox", &mut problems) },
            edtHost: Edit { id: handles::resolve(ui, root, "edtHost", "Edit", &mut problems) },
            edtPorta: Edit { id: handles::resolve(ui, root, "edtPorta", "Edit", &mut problems) },
            edtBanco: Edit { id: handles::resolve(ui, root, "edtBanco", "Edit", &mut problems) },
            edtUsuario: Edit { id: handles::resolve(ui, root, "edtUsuario", "Edit", &mut problems) },
            edtSenha: Edit { id: handles::resolve(ui, root, "edtSenha", "Edit", &mut problems) },
            pnlBotoesImportar: FlowLayout { id: handles::resolve(ui, root, "pnlBotoesImportar", "FlowLayout", &mut problems) },
            btnImportar: Button { id: handles::resolve(ui, root, "btnImportar", "Button", &mut problems) },
            btnExemplo: Button { id: handles::resolve(ui, root, "btnExemplo", "Button", &mut problems) },
            lblImportar: Label { id: handles::resolve(ui, root, "lblImportar", "Label", &mut problems) },
            lblTituloJson: Label { id: handles::resolve(ui, root, "lblTituloJson", "Label", &mut problems) },
            lblAjudaJson: Label { id: handles::resolve(ui, root, "lblAjudaJson", "Label", &mut problems) },
            edtArquivoJson: Edit { id: handles::resolve(ui, root, "edtArquivoJson", "Edit", &mut problems) },
            pnlBotoesJson: FlowLayout { id: handles::resolve(ui, root, "pnlBotoesJson", "FlowLayout", &mut problems) },
            btnEscolherJson: Button { id: handles::resolve(ui, root, "btnEscolherJson", "Button", &mut problems) },
            btnImportarJson: Button { id: handles::resolve(ui, root, "btnImportarJson", "Button", &mut problems) },
            lblImportarJson: Label { id: handles::resolve(ui, root, "lblImportarJson", "Label", &mut problems) },
            tabMcp: TabItem { id: handles::resolve(ui, root, "tabMcp", "TabItem", &mut problems) },
            scrMcp: ScrollBox { id: handles::resolve(ui, root, "scrMcp", "ScrollBox", &mut problems) },
            chkMcp: CheckBox { id: handles::resolve(ui, root, "chkMcp", "CheckBox", &mut problems) },
            lblMcp: Label { id: handles::resolve(ui, root, "lblMcp", "Label", &mut problems) },
            memMcpConfig: CodeEditor { id: handles::resolve(ui, root, "memMcpConfig", "CodeEditor", &mut problems) },
            lblTituloAuditoria: Label { id: handles::resolve(ui, root, "lblTituloAuditoria", "Label", &mut problems) },
            pnlBotoesAuditoria: FlowLayout { id: handles::resolve(ui, root, "pnlBotoesAuditoria", "FlowLayout", &mut problems) },
            btnAtualizarLog: Button { id: handles::resolve(ui, root, "btnAtualizarLog", "Button", &mut problems) },
            lstAuditoria: ListBox { id: handles::resolve(ui, root, "lstAuditoria", "ListBox", &mut problems) },
            splLateral: Splitter { id: handles::resolve(ui, root, "splLateral", "Splitter", &mut problems) },
            pnlDesenho: Panel { id: handles::resolve(ui, root, "pnlDesenho", "Panel", &mut problems) },
            pnlDepois: Panel { id: handles::resolve(ui, root, "pnlDepois", "Panel", &mut problems) },
            pnlAntes: Panel { id: handles::resolve(ui, root, "pnlAntes", "Panel", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmFluxos não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmFluxosComponents {
            form: instance.form,
            dlgJson: instance.dlgJson,
            tmrPasso: instance.tmrPasso,
            tmrAnim: instance.tmrAnim,
            pnlTopo: instance.pnlTopo,
            cmbProjeto: instance.cmbProjeto,
            btnNovoProjeto: instance.btnNovoProjeto,
            btnRenomearProjeto: instance.btnRenomearProjeto,
            btnApagarProjeto: instance.btnApagarProjeto,
            cmbVisao: instance.cmbVisao,
            cmbArea: instance.cmbArea,
            btnOrganizar: instance.btnOrganizar,
            btnSalvarLayout: instance.btnSalvarLayout,
            btnEnquadrar: instance.btnEnquadrar,
            edtBusca: instance.edtBusca,
            lblZoom: instance.lblZoom,
            edtQa: instance.edtQa,
            lblStatus: instance.lblStatus,
            pnlLateral: instance.pnlLateral,
            tabLateral: instance.tabLateral,
            tabDetalhes: instance.tabDetalhes,
            scrDetalhes: instance.scrDetalhes,
            lblTituloAreas: instance.lblTituloAreas,
            lblAjudaAreas: instance.lblAjudaAreas,
            lstTabelas: instance.lstTabelas,
            pnlEnviarArea: instance.pnlEnviarArea,
            cmbAreaDestino: instance.cmbAreaDestino,
            btnEnviarArea: instance.btnEnviarArea,
            lblEditarArea: instance.lblEditarArea,
            edtNomeArea: instance.edtNomeArea,
            pnlAreaCampos: instance.pnlAreaCampos,
            edtCorArea: instance.edtCorArea,
            cmbAreaMae: instance.cmbAreaMae,
            pnlBotoesArea: instance.pnlBotoesArea,
            btnNovaArea: instance.btnNovaArea,
            btnSalvarArea: instance.btnSalvarArea,
            btnRecolherArea: instance.btnRecolherArea,
            btnApagarArea: instance.btnApagarArea,
            lblDetalhe: instance.lblDetalhe,
            lblDetalheInfo: instance.lblDetalheInfo,
            lstCampos: instance.lstCampos,
            lblEditarTabela: instance.lblEditarTabela,
            edtNomeTabela: instance.edtNomeTabela,
            edtDescTabela: instance.edtDescTabela,
            lblAjudaCampos: instance.lblAjudaCampos,
            memCampos: instance.memCampos,
            lblAjudaIndices: instance.lblAjudaIndices,
            memIndices: instance.memIndices,
            pnlBotoesTabela: instance.pnlBotoesTabela,
            btnNovaTabela: instance.btnNovaTabela,
            btnSalvarTabela: instance.btnSalvarTabela,
            btnApagarTabela: instance.btnApagarTabela,
            tabAcoes: instance.tabAcoes,
            scrAcoes: instance.scrAcoes,
            lblTituloAcoes: instance.lblTituloAcoes,
            lstAcoes: instance.lstAcoes,
            lblTituloPasso: instance.lblTituloPasso,
            lblPasso: instance.lblPasso,
            pnlPasso: instance.pnlPasso,
            btnAnterior: instance.btnAnterior,
            btnProximo: instance.btnProximo,
            btnTocar: instance.btnTocar,
            btnLimparPasso: instance.btnLimparPasso,
            lblLegenda: instance.lblLegenda,
            lblEditarAcao: instance.lblEditarAcao,
            edtNomeAcao: instance.edtNomeAcao,
            lblAjudaOps: instance.lblAjudaOps,
            memOperacoes: instance.memOperacoes,
            pnlBotoesAcao: instance.pnlBotoesAcao,
            btnNovaAcao: instance.btnNovaAcao,
            btnSalvarAcao: instance.btnSalvarAcao,
            btnApagarAcao: instance.btnApagarAcao,
            lblTituloFluxos: instance.lblTituloFluxos,
            lstFluxos: instance.lstFluxos,
            edtNomeFluxo: instance.edtNomeFluxo,
            lblAjudaPassos: instance.lblAjudaPassos,
            memPassos: instance.memPassos,
            pnlBotoesFluxo: instance.pnlBotoesFluxo,
            btnNovoFluxo: instance.btnNovoFluxo,
            btnSalvarFluxo: instance.btnSalvarFluxo,
            btnApagarFluxo: instance.btnApagarFluxo,
            tabPropostas: instance.tabPropostas,
            scrPropostas: instance.scrPropostas,
            lblAjudaPropostas: instance.lblAjudaPropostas,
            lstPropostas: instance.lstPropostas,
            lblProposta: instance.lblProposta,
            memProposta: instance.memProposta,
            cmbComparar: instance.cmbComparar,
            lblLegendaProposta: instance.lblLegendaProposta,
            pnlBotoesProposta: instance.pnlBotoesProposta,
            btnAceitar: instance.btnAceitar,
            btnRecusar: instance.btnRecusar,
            lblNovaProposta: instance.lblNovaProposta,
            edtTituloProposta: instance.edtTituloProposta,
            memNovaProposta: instance.memNovaProposta,
            pnlBotoesNovaProposta: instance.pnlBotoesNovaProposta,
            btnCriarProposta: instance.btnCriarProposta,
            tabImportar: instance.tabImportar,
            scrImportar: instance.scrImportar,
            lblAjudaImportar: instance.lblAjudaImportar,
            cmbTipo: instance.cmbTipo,
            edtHost: instance.edtHost,
            edtPorta: instance.edtPorta,
            edtBanco: instance.edtBanco,
            edtUsuario: instance.edtUsuario,
            edtSenha: instance.edtSenha,
            pnlBotoesImportar: instance.pnlBotoesImportar,
            btnImportar: instance.btnImportar,
            btnExemplo: instance.btnExemplo,
            lblImportar: instance.lblImportar,
            lblTituloJson: instance.lblTituloJson,
            lblAjudaJson: instance.lblAjudaJson,
            edtArquivoJson: instance.edtArquivoJson,
            pnlBotoesJson: instance.pnlBotoesJson,
            btnEscolherJson: instance.btnEscolherJson,
            btnImportarJson: instance.btnImportarJson,
            lblImportarJson: instance.lblImportarJson,
            tabMcp: instance.tabMcp,
            scrMcp: instance.scrMcp,
            chkMcp: instance.chkMcp,
            lblMcp: instance.lblMcp,
            memMcpConfig: instance.memMcpConfig,
            lblTituloAuditoria: instance.lblTituloAuditoria,
            pnlBotoesAuditoria: instance.pnlBotoesAuditoria,
            btnAtualizarLog: instance.btnAtualizarLog,
            lstAuditoria: instance.lstAuditoria,
            splLateral: instance.splLateral,
            pnlDesenho: instance.pnlDesenho,
            pnlDepois: instance.pnlDepois,
            pnlAntes: instance.pnlAntes,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmFluxos aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmFluxos chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmFluxosComponents> {
        ui.form_components(ui.find_path("frmFluxos")?)
    }

    /// Cria o frmFluxos (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmFluxos")
    }

    /// Cria mais um frmFluxos dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmFluxos`, `frmFluxos2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmFluxosComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmFluxos")?;
        let name = ui.free_name_in(parent, "frmFluxos");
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

    /// Os componentes de uma instância do frmFluxos (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmFluxosComponents> {
        ui.form_components(root)
    }

    /// O frmFluxos aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmFluxos, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmFluxos> {
        ui.form_instance(ui.find_path("frmFluxos")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmFluxos> {
        let form = ui.find_path("frmFluxos")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnNovoProjeto" => Some(self.btnNovoProjeto),
            "btnRenomearProjeto" => Some(self.btnRenomearProjeto),
            "btnApagarProjeto" => Some(self.btnApagarProjeto),
            "btnOrganizar" => Some(self.btnOrganizar),
            "btnSalvarLayout" => Some(self.btnSalvarLayout),
            "btnEnquadrar" => Some(self.btnEnquadrar),
            "btnEnviarArea" => Some(self.btnEnviarArea),
            "btnNovaArea" => Some(self.btnNovaArea),
            "btnSalvarArea" => Some(self.btnSalvarArea),
            "btnRecolherArea" => Some(self.btnRecolherArea),
            "btnApagarArea" => Some(self.btnApagarArea),
            "btnNovaTabela" => Some(self.btnNovaTabela),
            "btnSalvarTabela" => Some(self.btnSalvarTabela),
            "btnApagarTabela" => Some(self.btnApagarTabela),
            "btnAnterior" => Some(self.btnAnterior),
            "btnProximo" => Some(self.btnProximo),
            "btnTocar" => Some(self.btnTocar),
            "btnLimparPasso" => Some(self.btnLimparPasso),
            "btnNovaAcao" => Some(self.btnNovaAcao),
            "btnSalvarAcao" => Some(self.btnSalvarAcao),
            "btnApagarAcao" => Some(self.btnApagarAcao),
            "btnNovoFluxo" => Some(self.btnNovoFluxo),
            "btnSalvarFluxo" => Some(self.btnSalvarFluxo),
            "btnApagarFluxo" => Some(self.btnApagarFluxo),
            "btnAceitar" => Some(self.btnAceitar),
            "btnRecusar" => Some(self.btnRecusar),
            "btnCriarProposta" => Some(self.btnCriarProposta),
            "btnImportar" => Some(self.btnImportar),
            "btnExemplo" => Some(self.btnExemplo),
            "btnEscolherJson" => Some(self.btnEscolherJson),
            "btnImportarJson" => Some(self.btnImportarJson),
            "btnAtualizarLog" => Some(self.btnAtualizarLog),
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
            "chkMcp" => Some(self.chkMcp),
            _ => None,
        }
    }

    /// O CheckBox que disparou o evento (`None` se o `sender` não é um CheckBox deste form).
    pub fn sender_as_check_box(&self, ui: &Ui, sender: ComponentId) -> Option<CheckBox> {
        self.find_check_box(ui.name(sender)?)
    }

    /// O CodeEditor deste form com o nome (`None` se não há um CodeEditor com ele).
    pub fn find_code_editor(&self, name: &str) -> Option<CodeEditor> {
        match name {
            "memCampos" => Some(self.memCampos),
            "memIndices" => Some(self.memIndices),
            "memOperacoes" => Some(self.memOperacoes),
            "memPassos" => Some(self.memPassos),
            "memProposta" => Some(self.memProposta),
            "memNovaProposta" => Some(self.memNovaProposta),
            "memMcpConfig" => Some(self.memMcpConfig),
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
            "cmbProjeto" => Some(self.cmbProjeto),
            "cmbVisao" => Some(self.cmbVisao),
            "cmbArea" => Some(self.cmbArea),
            "cmbAreaDestino" => Some(self.cmbAreaDestino),
            "cmbAreaMae" => Some(self.cmbAreaMae),
            "cmbComparar" => Some(self.cmbComparar),
            "cmbTipo" => Some(self.cmbTipo),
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
            "edtBusca" => Some(self.edtBusca),
            "edtQa" => Some(self.edtQa),
            "edtNomeArea" => Some(self.edtNomeArea),
            "edtCorArea" => Some(self.edtCorArea),
            "edtNomeTabela" => Some(self.edtNomeTabela),
            "edtDescTabela" => Some(self.edtDescTabela),
            "edtNomeAcao" => Some(self.edtNomeAcao),
            "edtNomeFluxo" => Some(self.edtNomeFluxo),
            "edtTituloProposta" => Some(self.edtTituloProposta),
            "edtHost" => Some(self.edtHost),
            "edtPorta" => Some(self.edtPorta),
            "edtBanco" => Some(self.edtBanco),
            "edtUsuario" => Some(self.edtUsuario),
            "edtSenha" => Some(self.edtSenha),
            "edtArquivoJson" => Some(self.edtArquivoJson),
            _ => None,
        }
    }

    /// O Edit que disparou o evento (`None` se o `sender` não é um Edit deste form).
    pub fn sender_as_edit(&self, ui: &Ui, sender: ComponentId) -> Option<Edit> {
        self.find_edit(ui.name(sender)?)
    }

    /// O FlowLayout deste form com o nome (`None` se não há um FlowLayout com ele).
    pub fn find_flow_layout(&self, name: &str) -> Option<FlowLayout> {
        match name {
            "pnlTopo" => Some(self.pnlTopo),
            "pnlEnviarArea" => Some(self.pnlEnviarArea),
            "pnlAreaCampos" => Some(self.pnlAreaCampos),
            "pnlBotoesArea" => Some(self.pnlBotoesArea),
            "pnlBotoesTabela" => Some(self.pnlBotoesTabela),
            "pnlPasso" => Some(self.pnlPasso),
            "pnlBotoesAcao" => Some(self.pnlBotoesAcao),
            "pnlBotoesFluxo" => Some(self.pnlBotoesFluxo),
            "pnlBotoesProposta" => Some(self.pnlBotoesProposta),
            "pnlBotoesNovaProposta" => Some(self.pnlBotoesNovaProposta),
            "pnlBotoesImportar" => Some(self.pnlBotoesImportar),
            "pnlBotoesJson" => Some(self.pnlBotoesJson),
            "pnlBotoesAuditoria" => Some(self.pnlBotoesAuditoria),
            _ => None,
        }
    }

    /// O FlowLayout que disparou o evento (`None` se o `sender` não é um FlowLayout deste form).
    pub fn sender_as_flow_layout(&self, ui: &Ui, sender: ComponentId) -> Option<FlowLayout> {
        self.find_flow_layout(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblZoom" => Some(self.lblZoom),
            "lblStatus" => Some(self.lblStatus),
            "lblTituloAreas" => Some(self.lblTituloAreas),
            "lblAjudaAreas" => Some(self.lblAjudaAreas),
            "lblEditarArea" => Some(self.lblEditarArea),
            "lblDetalhe" => Some(self.lblDetalhe),
            "lblDetalheInfo" => Some(self.lblDetalheInfo),
            "lblEditarTabela" => Some(self.lblEditarTabela),
            "lblAjudaCampos" => Some(self.lblAjudaCampos),
            "lblAjudaIndices" => Some(self.lblAjudaIndices),
            "lblTituloAcoes" => Some(self.lblTituloAcoes),
            "lblTituloPasso" => Some(self.lblTituloPasso),
            "lblPasso" => Some(self.lblPasso),
            "lblLegenda" => Some(self.lblLegenda),
            "lblEditarAcao" => Some(self.lblEditarAcao),
            "lblAjudaOps" => Some(self.lblAjudaOps),
            "lblTituloFluxos" => Some(self.lblTituloFluxos),
            "lblAjudaPassos" => Some(self.lblAjudaPassos),
            "lblAjudaPropostas" => Some(self.lblAjudaPropostas),
            "lblProposta" => Some(self.lblProposta),
            "lblLegendaProposta" => Some(self.lblLegendaProposta),
            "lblNovaProposta" => Some(self.lblNovaProposta),
            "lblAjudaImportar" => Some(self.lblAjudaImportar),
            "lblImportar" => Some(self.lblImportar),
            "lblTituloJson" => Some(self.lblTituloJson),
            "lblAjudaJson" => Some(self.lblAjudaJson),
            "lblImportarJson" => Some(self.lblImportarJson),
            "lblMcp" => Some(self.lblMcp),
            "lblTituloAuditoria" => Some(self.lblTituloAuditoria),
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
            "lstTabelas" => Some(self.lstTabelas),
            "lstCampos" => Some(self.lstCampos),
            "lstAcoes" => Some(self.lstAcoes),
            "lstFluxos" => Some(self.lstFluxos),
            "lstPropostas" => Some(self.lstPropostas),
            "lstAuditoria" => Some(self.lstAuditoria),
            _ => None,
        }
    }

    /// O ListBox que disparou o evento (`None` se o `sender` não é um ListBox deste form).
    pub fn sender_as_list_box(&self, ui: &Ui, sender: ComponentId) -> Option<ListBox> {
        self.find_list_box(ui.name(sender)?)
    }

    /// O OpenDialog deste form com o nome (`None` se não há um OpenDialog com ele).
    pub fn find_open_dialog(&self, name: &str) -> Option<OpenDialog> {
        match name {
            "dlgJson" => Some(self.dlgJson),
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
            "pnlLateral" => Some(self.pnlLateral),
            "pnlDesenho" => Some(self.pnlDesenho),
            "pnlDepois" => Some(self.pnlDepois),
            "pnlAntes" => Some(self.pnlAntes),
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
            "scrDetalhes" => Some(self.scrDetalhes),
            "scrAcoes" => Some(self.scrAcoes),
            "scrPropostas" => Some(self.scrPropostas),
            "scrImportar" => Some(self.scrImportar),
            "scrMcp" => Some(self.scrMcp),
            _ => None,
        }
    }

    /// O ScrollBox que disparou o evento (`None` se o `sender` não é um ScrollBox deste form).
    pub fn sender_as_scroll_box(&self, ui: &Ui, sender: ComponentId) -> Option<ScrollBox> {
        self.find_scroll_box(ui.name(sender)?)
    }

    /// O Splitter deste form com o nome (`None` se não há um Splitter com ele).
    pub fn find_splitter(&self, name: &str) -> Option<Splitter> {
        match name {
            "splLateral" => Some(self.splLateral),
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
            "tabDetalhes" => Some(self.tabDetalhes),
            "tabAcoes" => Some(self.tabAcoes),
            "tabPropostas" => Some(self.tabPropostas),
            "tabImportar" => Some(self.tabImportar),
            "tabMcp" => Some(self.tabMcp),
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
            "tmrPasso" => Some(self.tmrPasso),
            "tmrAnim" => Some(self.tmrAnim),
            _ => None,
        }
    }

    /// O Timer que disparou o evento (`None` se o `sender` não é um Timer deste form).
    pub fn sender_as_timer(&self, ui: &Ui, sender: ComponentId) -> Option<Timer> {
        self.find_timer(ui.name(sender)?)
    }
}
