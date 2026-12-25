
/// O form frmBanco: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmBanco {
    pub form: Form,
    pub dlgAbrir: OpenDialog,
    pub dlgImportar: OpenDialog,
    pub dlgSqlite: OpenDialog,
    pub dlgExportar: SaveDialog,
    pub tmrLeitura: Timer,
    pub stoBanco: LocalStorage,
    pub clpBanco: Clipboard,
    pub pnlTopo: FlowLayout,
    pub btnNovo: Button,
    pub btnDesfazer: Button,
    pub btnRefazer: Button,
    pub btnAbrir: Button,
    pub btnSalvar: Button,
    pub btnImportarSql: Button,
    pub btnPng: Button,
    pub btnSvg: Button,
    pub btnPdf: Button,
    pub btnExcel: Button,
    pub edtQaCaminho: Edit,
    pub lblStatus: Label,
    pub pnlLateral: Panel,
    pub tabLateral: TabControl,
    pub tabConexao: TabItem,
    pub scrConexao: ScrollBox,
    pub lblTipo: Label,
    pub cmbTipo: ComboBox,
    pub lblServidor: Label,
    pub pnlServidor: Panel,
    pub edtHost: Edit,
    pub edtPorta: Edit,
    pub lblBanco: Label,
    pub pnlBanco: Panel,
    pub edtBanco: Edit,
    pub btnEscolherSqlite: Button,
    pub lblUsuario: Label,
    pub edtUsuario: Edit,
    pub edtSenha: Edit,
    pub chkLembrar: CheckBox,
    pub btnLer: Button,
    pub btnCancelarLeitura: Button,
    pub lblConexao: Label,
    pub lblSalvas: Label,
    pub pnlSalvas: Panel,
    pub cmbSalvas: ComboBox,
    pub btnEsquecer: Button,
    pub tabTabelas: TabItem,
    pub edtFiltro: Edit,
    pub cmbSchema: ComboBox,
    pub chkInferidas: CheckBox,
    pub chkPlural: CheckBox,
    pub chkSchema: CheckBox,
    pub pnlAcoesTabelas: FlowLayout,
    pub btnSoFiltradas: Button,
    pub btnTodas: Button,
    pub btnOcultar: Button,
    pub btnCompactar: Button,
    pub lblContagem: Label,
    pub lstTabelas: ListBox,
    pub tabEditar: TabItem,
    pub lblAjuda: Label,
    pub lblNomeTabela: Label,
    pub edtNomeTabela: Edit,
    pub pnlEditarBase: Panel,
    pub pnlAcoesEditar: FlowLayout,
    pub btnVoltarAba: Button,
    pub btnAplicar: Button,
    pub btnNovaTabela: Button,
    pub btnExcluirTabela: Button,
    pub pnlDdl: Panel,
    pub cmbDialeto: ComboBox,
    pub btnDdl: Button,
    pub memColunas: CodeEditor,
    pub splLateral: Splitter,
    pub pnlCanvas: Panel,
    pub pnlZoom: FlowLayout,
    pub btnMenos: Button,
    pub lblZoom: Label,
    pub btnMais: Button,
    pub btnEnquadrar: Button,
    pub btnOrganizar: Button,
    pub edtBusca: Edit,
    pub estVazio: EmptyState,
    pub pnlDesenho: Panel,
    pub pnlConfirma: Panel,
    pub lblConfirma: Label,
    pub btnConfirmaNao: Button,
    pub btnConfirmaSim: Button,
    pub data: super::banco_banco::Data,
}

/// Os componentes do frmBanco sem o estado, para o código fora dos handlers
/// (`FrmBanco::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmBancoComponents {
    pub form: Form,
    pub dlgAbrir: OpenDialog,
    pub dlgImportar: OpenDialog,
    pub dlgSqlite: OpenDialog,
    pub dlgExportar: SaveDialog,
    pub tmrLeitura: Timer,
    pub stoBanco: LocalStorage,
    pub clpBanco: Clipboard,
    pub pnlTopo: FlowLayout,
    pub btnNovo: Button,
    pub btnDesfazer: Button,
    pub btnRefazer: Button,
    pub btnAbrir: Button,
    pub btnSalvar: Button,
    pub btnImportarSql: Button,
    pub btnPng: Button,
    pub btnSvg: Button,
    pub btnPdf: Button,
    pub btnExcel: Button,
    pub edtQaCaminho: Edit,
    pub lblStatus: Label,
    pub pnlLateral: Panel,
    pub tabLateral: TabControl,
    pub tabConexao: TabItem,
    pub scrConexao: ScrollBox,
    pub lblTipo: Label,
    pub cmbTipo: ComboBox,
    pub lblServidor: Label,
    pub pnlServidor: Panel,
    pub edtHost: Edit,
    pub edtPorta: Edit,
    pub lblBanco: Label,
    pub pnlBanco: Panel,
    pub edtBanco: Edit,
    pub btnEscolherSqlite: Button,
    pub lblUsuario: Label,
    pub edtUsuario: Edit,
    pub edtSenha: Edit,
    pub chkLembrar: CheckBox,
    pub btnLer: Button,
    pub btnCancelarLeitura: Button,
    pub lblConexao: Label,
    pub lblSalvas: Label,
    pub pnlSalvas: Panel,
    pub cmbSalvas: ComboBox,
    pub btnEsquecer: Button,
    pub tabTabelas: TabItem,
    pub edtFiltro: Edit,
    pub cmbSchema: ComboBox,
    pub chkInferidas: CheckBox,
    pub chkPlural: CheckBox,
    pub chkSchema: CheckBox,
    pub pnlAcoesTabelas: FlowLayout,
    pub btnSoFiltradas: Button,
    pub btnTodas: Button,
    pub btnOcultar: Button,
    pub btnCompactar: Button,
    pub lblContagem: Label,
    pub lstTabelas: ListBox,
    pub tabEditar: TabItem,
    pub lblAjuda: Label,
    pub lblNomeTabela: Label,
    pub edtNomeTabela: Edit,
    pub pnlEditarBase: Panel,
    pub pnlAcoesEditar: FlowLayout,
    pub btnVoltarAba: Button,
    pub btnAplicar: Button,
    pub btnNovaTabela: Button,
    pub btnExcluirTabela: Button,
    pub pnlDdl: Panel,
    pub cmbDialeto: ComboBox,
    pub btnDdl: Button,
    pub memColunas: CodeEditor,
    pub splLateral: Splitter,
    pub pnlCanvas: Panel,
    pub pnlZoom: FlowLayout,
    pub btnMenos: Button,
    pub lblZoom: Label,
    pub btnMais: Button,
    pub btnEnquadrar: Button,
    pub btnOrganizar: Button,
    pub edtBusca: Edit,
    pub estVazio: EmptyState,
    pub pnlDesenho: Panel,
    pub pnlConfirma: Panel,
    pub lblConfirma: Label,
    pub btnConfirmaNao: Button,
    pub btnConfirmaSim: Button,
}

impl std::ops::Deref for FrmBanco {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmBanco {
    /// Monta a instância de um frmBanco recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            dlgAbrir: OpenDialog { id: handles::resolve(ui, root, "dlgAbrir", "OpenDialog", &mut problems) },
            dlgImportar: OpenDialog { id: handles::resolve(ui, root, "dlgImportar", "OpenDialog", &mut problems) },
            dlgSqlite: OpenDialog { id: handles::resolve(ui, root, "dlgSqlite", "OpenDialog", &mut problems) },
            dlgExportar: SaveDialog { id: handles::resolve(ui, root, "dlgExportar", "SaveDialog", &mut problems) },
            tmrLeitura: Timer { id: handles::resolve(ui, root, "tmrLeitura", "Timer", &mut problems) },
            stoBanco: LocalStorage { id: handles::resolve(ui, root, "stoBanco", "LocalStorage", &mut problems) },
            clpBanco: Clipboard { id: handles::resolve(ui, root, "clpBanco", "Clipboard", &mut problems) },
            pnlTopo: FlowLayout { id: handles::resolve(ui, root, "pnlTopo", "FlowLayout", &mut problems) },
            btnNovo: Button { id: handles::resolve(ui, root, "btnNovo", "Button", &mut problems) },
            btnDesfazer: Button { id: handles::resolve(ui, root, "btnDesfazer", "Button", &mut problems) },
            btnRefazer: Button { id: handles::resolve(ui, root, "btnRefazer", "Button", &mut problems) },
            btnAbrir: Button { id: handles::resolve(ui, root, "btnAbrir", "Button", &mut problems) },
            btnSalvar: Button { id: handles::resolve(ui, root, "btnSalvar", "Button", &mut problems) },
            btnImportarSql: Button { id: handles::resolve(ui, root, "btnImportarSql", "Button", &mut problems) },
            btnPng: Button { id: handles::resolve(ui, root, "btnPng", "Button", &mut problems) },
            btnSvg: Button { id: handles::resolve(ui, root, "btnSvg", "Button", &mut problems) },
            btnPdf: Button { id: handles::resolve(ui, root, "btnPdf", "Button", &mut problems) },
            btnExcel: Button { id: handles::resolve(ui, root, "btnExcel", "Button", &mut problems) },
            edtQaCaminho: Edit { id: handles::resolve(ui, root, "edtQaCaminho", "Edit", &mut problems) },
            lblStatus: Label { id: handles::resolve(ui, root, "lblStatus", "Label", &mut problems) },
            pnlLateral: Panel { id: handles::resolve(ui, root, "pnlLateral", "Panel", &mut problems) },
            tabLateral: TabControl { id: handles::resolve(ui, root, "tabLateral", "TabControl", &mut problems) },
            tabConexao: TabItem { id: handles::resolve(ui, root, "tabConexao", "TabItem", &mut problems) },
            scrConexao: ScrollBox { id: handles::resolve(ui, root, "scrConexao", "ScrollBox", &mut problems) },
            lblTipo: Label { id: handles::resolve(ui, root, "lblTipo", "Label", &mut problems) },
            cmbTipo: ComboBox { id: handles::resolve(ui, root, "cmbTipo", "ComboBox", &mut problems) },
            lblServidor: Label { id: handles::resolve(ui, root, "lblServidor", "Label", &mut problems) },
            pnlServidor: Panel { id: handles::resolve(ui, root, "pnlServidor", "Panel", &mut problems) },
            edtHost: Edit { id: handles::resolve(ui, root, "edtHost", "Edit", &mut problems) },
            edtPorta: Edit { id: handles::resolve(ui, root, "edtPorta", "Edit", &mut problems) },
            lblBanco: Label { id: handles::resolve(ui, root, "lblBanco", "Label", &mut problems) },
            pnlBanco: Panel { id: handles::resolve(ui, root, "pnlBanco", "Panel", &mut problems) },
            edtBanco: Edit { id: handles::resolve(ui, root, "edtBanco", "Edit", &mut problems) },
            btnEscolherSqlite: Button { id: handles::resolve(ui, root, "btnEscolherSqlite", "Button", &mut problems) },
            lblUsuario: Label { id: handles::resolve(ui, root, "lblUsuario", "Label", &mut problems) },
            edtUsuario: Edit { id: handles::resolve(ui, root, "edtUsuario", "Edit", &mut problems) },
            edtSenha: Edit { id: handles::resolve(ui, root, "edtSenha", "Edit", &mut problems) },
            chkLembrar: CheckBox { id: handles::resolve(ui, root, "chkLembrar", "CheckBox", &mut problems) },
            btnLer: Button { id: handles::resolve(ui, root, "btnLer", "Button", &mut problems) },
            btnCancelarLeitura: Button { id: handles::resolve(ui, root, "btnCancelarLeitura", "Button", &mut problems) },
            lblConexao: Label { id: handles::resolve(ui, root, "lblConexao", "Label", &mut problems) },
            lblSalvas: Label { id: handles::resolve(ui, root, "lblSalvas", "Label", &mut problems) },
            pnlSalvas: Panel { id: handles::resolve(ui, root, "pnlSalvas", "Panel", &mut problems) },
            cmbSalvas: ComboBox { id: handles::resolve(ui, root, "cmbSalvas", "ComboBox", &mut problems) },
            btnEsquecer: Button { id: handles::resolve(ui, root, "btnEsquecer", "Button", &mut problems) },
            tabTabelas: TabItem { id: handles::resolve(ui, root, "tabTabelas", "TabItem", &mut problems) },
            edtFiltro: Edit { id: handles::resolve(ui, root, "edtFiltro", "Edit", &mut problems) },
            cmbSchema: ComboBox { id: handles::resolve(ui, root, "cmbSchema", "ComboBox", &mut problems) },
            chkInferidas: CheckBox { id: handles::resolve(ui, root, "chkInferidas", "CheckBox", &mut problems) },
            chkPlural: CheckBox { id: handles::resolve(ui, root, "chkPlural", "CheckBox", &mut problems) },
            chkSchema: CheckBox { id: handles::resolve(ui, root, "chkSchema", "CheckBox", &mut problems) },
            pnlAcoesTabelas: FlowLayout { id: handles::resolve(ui, root, "pnlAcoesTabelas", "FlowLayout", &mut problems) },
            btnSoFiltradas: Button { id: handles::resolve(ui, root, "btnSoFiltradas", "Button", &mut problems) },
            btnTodas: Button { id: handles::resolve(ui, root, "btnTodas", "Button", &mut problems) },
            btnOcultar: Button { id: handles::resolve(ui, root, "btnOcultar", "Button", &mut problems) },
            btnCompactar: Button { id: handles::resolve(ui, root, "btnCompactar", "Button", &mut problems) },
            lblContagem: Label { id: handles::resolve(ui, root, "lblContagem", "Label", &mut problems) },
            lstTabelas: ListBox { id: handles::resolve(ui, root, "lstTabelas", "ListBox", &mut problems) },
            tabEditar: TabItem { id: handles::resolve(ui, root, "tabEditar", "TabItem", &mut problems) },
            lblAjuda: Label { id: handles::resolve(ui, root, "lblAjuda", "Label", &mut problems) },
            lblNomeTabela: Label { id: handles::resolve(ui, root, "lblNomeTabela", "Label", &mut problems) },
            edtNomeTabela: Edit { id: handles::resolve(ui, root, "edtNomeTabela", "Edit", &mut problems) },
            pnlEditarBase: Panel { id: handles::resolve(ui, root, "pnlEditarBase", "Panel", &mut problems) },
            pnlAcoesEditar: FlowLayout { id: handles::resolve(ui, root, "pnlAcoesEditar", "FlowLayout", &mut problems) },
            btnVoltarAba: Button { id: handles::resolve(ui, root, "btnVoltarAba", "Button", &mut problems) },
            btnAplicar: Button { id: handles::resolve(ui, root, "btnAplicar", "Button", &mut problems) },
            btnNovaTabela: Button { id: handles::resolve(ui, root, "btnNovaTabela", "Button", &mut problems) },
            btnExcluirTabela: Button { id: handles::resolve(ui, root, "btnExcluirTabela", "Button", &mut problems) },
            pnlDdl: Panel { id: handles::resolve(ui, root, "pnlDdl", "Panel", &mut problems) },
            cmbDialeto: ComboBox { id: handles::resolve(ui, root, "cmbDialeto", "ComboBox", &mut problems) },
            btnDdl: Button { id: handles::resolve(ui, root, "btnDdl", "Button", &mut problems) },
            memColunas: CodeEditor { id: handles::resolve(ui, root, "memColunas", "CodeEditor", &mut problems) },
            splLateral: Splitter { id: handles::resolve(ui, root, "splLateral", "Splitter", &mut problems) },
            pnlCanvas: Panel { id: handles::resolve(ui, root, "pnlCanvas", "Panel", &mut problems) },
            pnlZoom: FlowLayout { id: handles::resolve(ui, root, "pnlZoom", "FlowLayout", &mut problems) },
            btnMenos: Button { id: handles::resolve(ui, root, "btnMenos", "Button", &mut problems) },
            lblZoom: Label { id: handles::resolve(ui, root, "lblZoom", "Label", &mut problems) },
            btnMais: Button { id: handles::resolve(ui, root, "btnMais", "Button", &mut problems) },
            btnEnquadrar: Button { id: handles::resolve(ui, root, "btnEnquadrar", "Button", &mut problems) },
            btnOrganizar: Button { id: handles::resolve(ui, root, "btnOrganizar", "Button", &mut problems) },
            edtBusca: Edit { id: handles::resolve(ui, root, "edtBusca", "Edit", &mut problems) },
            estVazio: EmptyState { id: handles::resolve(ui, root, "estVazio", "EmptyState", &mut problems) },
            pnlDesenho: Panel { id: handles::resolve(ui, root, "pnlDesenho", "Panel", &mut problems) },
            pnlConfirma: Panel { id: handles::resolve(ui, root, "pnlConfirma", "Panel", &mut problems) },
            lblConfirma: Label { id: handles::resolve(ui, root, "lblConfirma", "Label", &mut problems) },
            btnConfirmaNao: Button { id: handles::resolve(ui, root, "btnConfirmaNao", "Button", &mut problems) },
            btnConfirmaSim: Button { id: handles::resolve(ui, root, "btnConfirmaSim", "Button", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmBanco não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmBancoComponents {
            form: instance.form,
            dlgAbrir: instance.dlgAbrir,
            dlgImportar: instance.dlgImportar,
            dlgSqlite: instance.dlgSqlite,
            dlgExportar: instance.dlgExportar,
            tmrLeitura: instance.tmrLeitura,
            stoBanco: instance.stoBanco,
            clpBanco: instance.clpBanco,
            pnlTopo: instance.pnlTopo,
            btnNovo: instance.btnNovo,
            btnDesfazer: instance.btnDesfazer,
            btnRefazer: instance.btnRefazer,
            btnAbrir: instance.btnAbrir,
            btnSalvar: instance.btnSalvar,
            btnImportarSql: instance.btnImportarSql,
            btnPng: instance.btnPng,
            btnSvg: instance.btnSvg,
            btnPdf: instance.btnPdf,
            btnExcel: instance.btnExcel,
            edtQaCaminho: instance.edtQaCaminho,
            lblStatus: instance.lblStatus,
            pnlLateral: instance.pnlLateral,
            tabLateral: instance.tabLateral,
            tabConexao: instance.tabConexao,
            scrConexao: instance.scrConexao,
            lblTipo: instance.lblTipo,
            cmbTipo: instance.cmbTipo,
            lblServidor: instance.lblServidor,
            pnlServidor: instance.pnlServidor,
            edtHost: instance.edtHost,
            edtPorta: instance.edtPorta,
            lblBanco: instance.lblBanco,
            pnlBanco: instance.pnlBanco,
            edtBanco: instance.edtBanco,
            btnEscolherSqlite: instance.btnEscolherSqlite,
            lblUsuario: instance.lblUsuario,
            edtUsuario: instance.edtUsuario,
            edtSenha: instance.edtSenha,
            chkLembrar: instance.chkLembrar,
            btnLer: instance.btnLer,
            btnCancelarLeitura: instance.btnCancelarLeitura,
            lblConexao: instance.lblConexao,
            lblSalvas: instance.lblSalvas,
            pnlSalvas: instance.pnlSalvas,
            cmbSalvas: instance.cmbSalvas,
            btnEsquecer: instance.btnEsquecer,
            tabTabelas: instance.tabTabelas,
            edtFiltro: instance.edtFiltro,
            cmbSchema: instance.cmbSchema,
            chkInferidas: instance.chkInferidas,
            chkPlural: instance.chkPlural,
            chkSchema: instance.chkSchema,
            pnlAcoesTabelas: instance.pnlAcoesTabelas,
            btnSoFiltradas: instance.btnSoFiltradas,
            btnTodas: instance.btnTodas,
            btnOcultar: instance.btnOcultar,
            btnCompactar: instance.btnCompactar,
            lblContagem: instance.lblContagem,
            lstTabelas: instance.lstTabelas,
            tabEditar: instance.tabEditar,
            lblAjuda: instance.lblAjuda,
            lblNomeTabela: instance.lblNomeTabela,
            edtNomeTabela: instance.edtNomeTabela,
            pnlEditarBase: instance.pnlEditarBase,
            pnlAcoesEditar: instance.pnlAcoesEditar,
            btnVoltarAba: instance.btnVoltarAba,
            btnAplicar: instance.btnAplicar,
            btnNovaTabela: instance.btnNovaTabela,
            btnExcluirTabela: instance.btnExcluirTabela,
            pnlDdl: instance.pnlDdl,
            cmbDialeto: instance.cmbDialeto,
            btnDdl: instance.btnDdl,
            memColunas: instance.memColunas,
            splLateral: instance.splLateral,
            pnlCanvas: instance.pnlCanvas,
            pnlZoom: instance.pnlZoom,
            btnMenos: instance.btnMenos,
            lblZoom: instance.lblZoom,
            btnMais: instance.btnMais,
            btnEnquadrar: instance.btnEnquadrar,
            btnOrganizar: instance.btnOrganizar,
            edtBusca: instance.edtBusca,
            estVazio: instance.estVazio,
            pnlDesenho: instance.pnlDesenho,
            pnlConfirma: instance.pnlConfirma,
            lblConfirma: instance.lblConfirma,
            btnConfirmaNao: instance.btnConfirmaNao,
            btnConfirmaSim: instance.btnConfirmaSim,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmBanco aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmBanco chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmBancoComponents> {
        ui.form_components(ui.find_path("frmBanco")?)
    }

    /// Cria o frmBanco (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmBanco")
    }

    /// Cria mais um frmBanco dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmBanco`, `frmBanco2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmBancoComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmBanco")?;
        let name = ui.free_name_in(parent, "frmBanco");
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

    /// Os componentes de uma instância do frmBanco (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmBancoComponents> {
        ui.form_components(root)
    }

    /// O frmBanco aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmBanco, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmBanco> {
        ui.form_instance(ui.find_path("frmBanco")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmBanco> {
        let form = ui.find_path("frmBanco")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnNovo" => Some(self.btnNovo),
            "btnDesfazer" => Some(self.btnDesfazer),
            "btnRefazer" => Some(self.btnRefazer),
            "btnAbrir" => Some(self.btnAbrir),
            "btnSalvar" => Some(self.btnSalvar),
            "btnImportarSql" => Some(self.btnImportarSql),
            "btnPng" => Some(self.btnPng),
            "btnSvg" => Some(self.btnSvg),
            "btnPdf" => Some(self.btnPdf),
            "btnExcel" => Some(self.btnExcel),
            "btnEscolherSqlite" => Some(self.btnEscolherSqlite),
            "btnLer" => Some(self.btnLer),
            "btnCancelarLeitura" => Some(self.btnCancelarLeitura),
            "btnEsquecer" => Some(self.btnEsquecer),
            "btnSoFiltradas" => Some(self.btnSoFiltradas),
            "btnTodas" => Some(self.btnTodas),
            "btnOcultar" => Some(self.btnOcultar),
            "btnCompactar" => Some(self.btnCompactar),
            "btnVoltarAba" => Some(self.btnVoltarAba),
            "btnAplicar" => Some(self.btnAplicar),
            "btnNovaTabela" => Some(self.btnNovaTabela),
            "btnExcluirTabela" => Some(self.btnExcluirTabela),
            "btnDdl" => Some(self.btnDdl),
            "btnMenos" => Some(self.btnMenos),
            "btnMais" => Some(self.btnMais),
            "btnEnquadrar" => Some(self.btnEnquadrar),
            "btnOrganizar" => Some(self.btnOrganizar),
            "btnConfirmaNao" => Some(self.btnConfirmaNao),
            "btnConfirmaSim" => Some(self.btnConfirmaSim),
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
            "chkLembrar" => Some(self.chkLembrar),
            "chkInferidas" => Some(self.chkInferidas),
            "chkPlural" => Some(self.chkPlural),
            "chkSchema" => Some(self.chkSchema),
            _ => None,
        }
    }

    /// O CheckBox que disparou o evento (`None` se o `sender` não é um CheckBox deste form).
    pub fn sender_as_check_box(&self, ui: &Ui, sender: ComponentId) -> Option<CheckBox> {
        self.find_check_box(ui.name(sender)?)
    }

    /// O Clipboard deste form com o nome (`None` se não há um Clipboard com ele).
    pub fn find_clipboard(&self, name: &str) -> Option<Clipboard> {
        match name {
            "clpBanco" => Some(self.clpBanco),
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
            "memColunas" => Some(self.memColunas),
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
            "cmbTipo" => Some(self.cmbTipo),
            "cmbSalvas" => Some(self.cmbSalvas),
            "cmbSchema" => Some(self.cmbSchema),
            "cmbDialeto" => Some(self.cmbDialeto),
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
            "edtQaCaminho" => Some(self.edtQaCaminho),
            "edtHost" => Some(self.edtHost),
            "edtPorta" => Some(self.edtPorta),
            "edtBanco" => Some(self.edtBanco),
            "edtUsuario" => Some(self.edtUsuario),
            "edtSenha" => Some(self.edtSenha),
            "edtFiltro" => Some(self.edtFiltro),
            "edtNomeTabela" => Some(self.edtNomeTabela),
            "edtBusca" => Some(self.edtBusca),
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
            "pnlTopo" => Some(self.pnlTopo),
            "pnlAcoesTabelas" => Some(self.pnlAcoesTabelas),
            "pnlAcoesEditar" => Some(self.pnlAcoesEditar),
            "pnlZoom" => Some(self.pnlZoom),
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
            "lblStatus" => Some(self.lblStatus),
            "lblTipo" => Some(self.lblTipo),
            "lblServidor" => Some(self.lblServidor),
            "lblBanco" => Some(self.lblBanco),
            "lblUsuario" => Some(self.lblUsuario),
            "lblConexao" => Some(self.lblConexao),
            "lblSalvas" => Some(self.lblSalvas),
            "lblContagem" => Some(self.lblContagem),
            "lblAjuda" => Some(self.lblAjuda),
            "lblNomeTabela" => Some(self.lblNomeTabela),
            "lblZoom" => Some(self.lblZoom),
            "lblConfirma" => Some(self.lblConfirma),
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
            "stoBanco" => Some(self.stoBanco),
            _ => None,
        }
    }

    /// O LocalStorage que disparou o evento (`None` se o `sender` não é um LocalStorage deste form).
    pub fn sender_as_local_storage(&self, ui: &Ui, sender: ComponentId) -> Option<LocalStorage> {
        self.find_local_storage(ui.name(sender)?)
    }

    /// O OpenDialog deste form com o nome (`None` se não há um OpenDialog com ele).
    pub fn find_open_dialog(&self, name: &str) -> Option<OpenDialog> {
        match name {
            "dlgAbrir" => Some(self.dlgAbrir),
            "dlgImportar" => Some(self.dlgImportar),
            "dlgSqlite" => Some(self.dlgSqlite),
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
            "pnlServidor" => Some(self.pnlServidor),
            "pnlBanco" => Some(self.pnlBanco),
            "pnlSalvas" => Some(self.pnlSalvas),
            "pnlEditarBase" => Some(self.pnlEditarBase),
            "pnlDdl" => Some(self.pnlDdl),
            "pnlCanvas" => Some(self.pnlCanvas),
            "pnlDesenho" => Some(self.pnlDesenho),
            "pnlConfirma" => Some(self.pnlConfirma),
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
            "dlgExportar" => Some(self.dlgExportar),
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
            "scrConexao" => Some(self.scrConexao),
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
            "tabConexao" => Some(self.tabConexao),
            "tabTabelas" => Some(self.tabTabelas),
            "tabEditar" => Some(self.tabEditar),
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
            "tmrLeitura" => Some(self.tmrLeitura),
            _ => None,
        }
    }

    /// O Timer que disparou o evento (`None` se o `sender` não é um Timer deste form).
    pub fn sender_as_timer(&self, ui: &Ui, sender: ComponentId) -> Option<Timer> {
        self.find_timer(ui.name(sender)?)
    }
}
