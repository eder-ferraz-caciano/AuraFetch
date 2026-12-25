//! Pasta e editor, Testes de API: carregar as suítes, abrir no editor, salvar, criar e importar.

#[allow(unused_imports)]
use super::*;

use crate::modulos::testes_api::rascunho;
use std::path::Path;

use crate::modulos::testes_api::{importacao, suite};

// #region Última pasta
// O arquivo que lembra a última pasta aberta
fn arquivo_ultima() -> Option<PathBuf> {
    crate::modulos::http::armazenamento::pasta_dados()
        .ok()
        .map(|p| p.join("testes-api").join("ultima-pasta.txt"))
}

// A última pasta aberta (se ainda existe)
pub(super) fn ultima() -> Option<PathBuf> {
    let texto = std::fs::read_to_string(arquivo_ultima()?).ok()?;
    let p = PathBuf::from(texto.trim());
    p.is_dir().then_some(p)
}

// Lembra a pasta para a próxima abertura
fn lembrar(pasta: &Path) {
    if let Some(a) = arquivo_ultima() {
        if let Some(d) = a.parent() {
            std::fs::create_dir_all(d).ok();
        }
        std::fs::write(a, pasta.display().to_string()).ok();
    }
}
// #endregion

/// Uma ação que espera a decisão sobre a mudança não salva.
#[derive(Debug, Clone, PartialEq)]
pub enum Pendente {
    AbrirSuite(PathBuf, Option<String>),
    AbrirPasta(PathBuf),
    Importar(PathBuf),
    Nova,
    /// Fechar a janela (o frmPrincipal fecha depois da resposta).
    Fechar,
    /// O arquivo mudou no disco: Sobrescrever, Recarregar ou Cancelar.
    Conflito,
    /// O rascunho recuperado foi escrito sobre um disco que mudou depois do crash:
    /// Manter rascunho, Usar o disco ou Comparar.
    ConflitoRascunho,
    /// A suíte aberta e suja sumiu do disco (apagada ou renomeada para o caminho dado):
    /// Salvar como novo, Seguir o novo nome (ou Descartar) ou Cancelar.
    Sumiu(Option<PathBuf>),
    /// Rascunho de um arquivo que sumiu com o app fechado: Recuperar como nova suíte,
    /// Descartar ou Depois (nada é apagado sem a resposta).
    Orfao(PathBuf),
    /// O relatório já existe (caminho do modo QA): Sobrescrever ou Cancelar.
    Sobrescrever(PathBuf),
}

/// A resposta da barra de mudança não salva.
pub enum Decisao {
    Salvar,
    Descartar,
    Cancelar,
}

impl FrmTestesApi {
    // #region Carregar
    // Abre a pasta: lê as suítes, monta a árvore e os ambientes
    pub(super) fn abrir_pasta(&mut self, ui: &mut Ui, pasta: PathBuf) {
        if self.data.cancelar.is_some() {
            crate::compartilhado::avisos::erro(ui, "Testes de API", "Espere a execução terminar (ou cancele) para trocar de pasta.");
            return;
        }
        // Caminho que não é pasta: o projeto atual fica como está (QA r4)
        if let Err(e) = suite::arquivos_da_pasta(&pasta) {
            crate::compartilhado::avisos::erro(ui, "Abrir pasta", &e);
            return;
        }
        if !self.pedir_se_sujo(ui, Pendente::AbrirPasta(pasta.clone())) {
            return;
        }
        lembrar(&pasta);
        self.data.pasta = Some(pasta);
        self.data.aberta = None;
        // O aviso do import é da pasta anterior (QA r5: voltava ao reabrir)
        self.data.aviso_import = None;
        self.data.caso = None;
        self.data.sujo = false;
        self.data.execucao = None;
        // Ao reabrir o app depois de um crash, abre a suíte que tem rascunho e avisa (QA r6)
        let com = rascunho::com_rascunho(suite::arquivos_da_pasta(self.data.pasta.as_ref().unwrap()).unwrap_or_default().iter().map(PathBuf::as_path));
        self.recarregar(ui, com.first().cloned());
        if !com.is_empty() {
            let nomes: Vec<String> = com.iter().map(|a| suite::nome_do_arquivo(a)).collect();
            crate::compartilhado::avisos::aviso(ui, "Há rascunho não salvo", &format!("em {}", nomes.join(", ")));
        }
        self.data.orfaos_adiados = false;
        self.oferecer_orfao(ui);
        self.limpar_resultado(ui);
    }

    // Lê de novo as suítes da pasta e reabre `abrir` (o arquivo)
    pub(super) fn recarregar(&mut self, ui: &mut Ui, abrir: Option<PathBuf>) {
        let Some(pasta) = self.data.pasta.clone() else { return };
        self.data.assinatura = assinatura(&pasta);
        self.data.suites = match suite::arquivos_da_pasta(&pasta) {
            Ok(arquivos) => arquivos
                .into_iter()
                .map(|a| Carregada { suite: suite::ler_arquivo(&a), arquivo: a })
                .collect(),
            Err(e) => {
                crate::compartilhado::avisos::erro(ui, "Testes de API", &e);
                Vec::new()
            }
        };
        self.preencher_ambientes(ui);
        self.redesenhar_suites(ui);
        // O buffer aberto continua o mesmo arquivo (a posição dele na lista pode ter mudado)
        if self.data.aberta.as_ref().is_some_and(|a| !self.data.suites.iter().any(|s| &s.arquivo == a)) && !self.data.sujo {
            self.data.aberta = None;
        }
        let indice = abrir.and_then(|a| self.data.suites.iter().position(|s| s.arquivo == a));
        match indice {
            Some(i) => self.abrir_suite(ui, i, None),
            None if !self.data.suites.is_empty() && self.data.aberta.is_none() => self.abrir_suite(ui, 0, None),
            None => self.selecionar_aberta(ui),
        }
        self.mostrar_estado(ui);
    }

    // A árvore das suítes com o resultado da última execução
    pub(super) fn redesenhar_suites(&mut self, ui: &mut Ui) {
        let nos = exibicao::arvore_suites(&self.data.suites, self.data.execucao.as_ref());
        if let Some(t) = ui.get_mut::<TreeView>(self.trvSuites.id()) {
            t.set_nodes(nos);
        }
        ui.invalidate();
    }

    // Os ambientes de todas as suítes (sem repetir), mantendo o escolhido
    fn preencher_ambientes(&mut self, ui: &mut Ui) {
        let atual = self.ambiente(ui);
        let mut nomes: Vec<String> = self
            .data
            .suites
            .iter()
            .filter_map(|s| s.suite.as_ref().ok())
            .flat_map(|s| s.ambientes.keys().cloned())
            .collect();
        nomes.sort();
        nomes.dedup();
        let mut itens = vec!["Sem ambiente".to_string()];
        itens.extend(nomes.iter().cloned());
        self.cmbAmbiente.set_items(ui, &itens);
        let indice = atual
            .and_then(|a| nomes.iter().position(|n| *n == a).map(|i| i + 1))
            .or_else(|| nomes.iter().position(|n| n == "dev").map(|i| i + 1))
            .unwrap_or(if nomes.is_empty() { 0 } else { 1 });
        self.cmbAmbiente.set_item_index(ui, indice as i64);
    }

    // O ambiente escolhido (None: sem ambiente)
    pub(super) fn ambiente(&self, ui: &Ui) -> Option<String> {
        let i = usize::try_from(self.cmbAmbiente.item_index(ui)).ok().filter(|i| *i > 0)?;
        self.cmbAmbiente.items(ui).get(i).cloned()
    }
    // #endregion

    // #region Editor
    // Abre a suíte `i` no editor (com mudança não salva na outra, salva antes se for válida)
    pub(super) fn abrir_suite(&mut self, ui: &mut Ui, i: usize, caso: Option<String>) {
        let Some(arquivo) = self.data.suites.get(i).map(|c| c.arquivo.clone()) else { return };
        let outra = self.data.aberta.as_ref() != Some(&arquivo);
        if outra && !self.pedir_se_sujo(ui, Pendente::AbrirSuite(arquivo.clone(), caso.clone())) {
            // A árvore volta para a suíte do buffer (não fica apontando para a outra)
            self.selecionar_aberta(ui);
            return;
        }
        if outra {
            let texto = std::fs::read_to_string(&arquivo).unwrap_or_default();
            let rascunho = rascunho::ler(&arquivo, &texto);
            self.data.aberta = Some(arquivo);
            self.carregar_buffer(ui, texto);
            // O app morreu com mudança não salva: o rascunho volta ao editor, sujo
            if let Some(r) = rascunho {
                self.memSuite.set_text(ui, r.texto.clone());
                self.data.sujo = true;
                self.data.aviso_rascunho = true;
                self.conferir_editor(ui, &r.texto);
                // O disco mudou depois do crash: não passa por cima sem perguntar (QA r6)
                if r.disco_mudou {
                    self.mostrar_conflito_rascunho(ui);
                }
            }
        }
        self.data.caso = caso;
        self.tabConteudo.set_tab_index(ui, 0);
        self.selecionar_aberta(ui);
        self.mostrar_estado(ui);
    }

    // Põe o texto no editor como o do disco (sem mudança não salva)
    fn carregar_buffer(&mut self, ui: &mut Ui, texto: String) {
        self.data.texto_salvo = texto.clone();
        self.memSuite.set_text(ui, texto.clone());
        self.data.sujo = false;
        self.data.aviso_rascunho = false;
        self.conferir_editor(ui, &texto);
    }

    // A posição da suíte do buffer na lista (para a árvore e o Rodar)
    pub(super) fn indice_aberta(&self) -> Option<usize> {
        let a = self.data.aberta.as_ref()?;
        self.data.suites.iter().position(|s| &s.arquivo == a)
    }

    // A suíte do buffer, como foi lida do disco
    pub(super) fn carregada_aberta(&self) -> Option<&Carregada> {
        self.indice_aberta().and_then(|i| self.data.suites.get(i))
    }

    // Seleciona na árvore o nó da suíte do buffer
    fn selecionar_aberta(&mut self, ui: &mut Ui) {
        let Some(i) = self.indice_aberta() else { return };
        let nos = exibicao::arvore_suites(&self.data.suites, self.data.execucao.as_ref());
        let caminho = exibicao::caminho_do_no(&nos, &format!("s{i}"));
        if let Some(t) = ui.get_mut::<TreeView>(self.trvSuites.id()) {
            t.set_selected_path(caminho);
        }
    }
    // #endregion

    // #region Mudança não salva
    // Com o editor sujo, guarda a ação e pergunta Salvar / Descartar / Cancelar (devolve se pode seguir já)
    pub(super) fn pedir_se_sujo(&mut self, ui: &mut Ui, acao: Pendente) -> bool {
        if !self.data.sujo {
            return true;
        }
        let nome = self.data.aberta.as_ref().map(|a| suite::nome_do_arquivo(a)).unwrap_or_default();
        let o_que = match &acao {
            Pendente::AbrirSuite(a, _) => format!("abrir \"{}\"", suite::nome_do_arquivo(a)),
            Pendente::AbrirPasta(p) => format!("abrir a pasta {}", p.display()),
            Pendente::Importar(a) => format!("importar {}", a.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()),
            Pendente::Nova => "criar uma suíte nova".into(),
            Pendente::Fechar => "fechar o AuraFetch".into(),
            _ => String::new(),
        };
        self.lblSujo.set_text(ui, format!("\"{nome}\" tem mudança não salva. Salvar antes de {o_que}?"));
        self.pnlSujo.set_visible(ui, true);
        self.data.pendente = Some(acao);
        false
    }

    // A resposta da barra: grava (só no arquivo do buffer), descarta ou desiste; depois segue a ação
    pub(super) fn decidir(&mut self, ui: &mut Ui, decisao: Decisao) {
        let Some(acao) = self.data.pendente.take() else {
            self.pnlSujo.set_visible(ui, false);
            return;
        };
        match acao {
            Pendente::Conflito => return self.decidir_conflito(ui, decisao),
            Pendente::ConflitoRascunho => return self.decidir_conflito_rascunho(ui, decisao),
            Pendente::Sumiu(novo) => return self.decidir_sumiu(ui, decisao, novo),
            Pendente::Orfao(origem) => return self.decidir_orfao(ui, decisao, origem),
            Pendente::Sobrescrever(destino) => {
                self.esconder_barra(ui);
                if matches!(decisao, Decisao::Salvar) {
                    self.gravar_relatorio(ui, destino);
                }
                return;
            }
            _ => {}
        }
        match decisao {
            Decisao::Cancelar => {
                self.esconder_barra(ui);
                self.selecionar_aberta(ui);
                return;
            }
            Decisao::Salvar if !self.salvar(ui) => {
                // YAML inválido: não grava, a barra continua e a ação espera (o conflito com o
                // disco troca a pergunta: a ação é pedida de novo depois)
                if self.data.pendente.is_none() {
                    self.data.pendente = Some(acao);
                }
                return;
            }
            Decisao::Salvar => {}
            Decisao::Descartar => {
                let texto = self.data.texto_salvo.clone();
                self.carregar_buffer(ui, texto);
                if let Some(a) = &self.data.aberta {
                    rascunho::apagar(a);
                }
            }
        }
        self.esconder_barra(ui);
        match acao {
            Pendente::AbrirSuite(a, caso) => {
                if let Some(i) = self.data.suites.iter().position(|s| s.arquivo == a) {
                    self.abrir_suite(ui, i, caso);
                }
            }
            Pendente::AbrirPasta(p) => self.abrir_pasta(ui, p),
            Pendente::Importar(a) => self.importar(ui, a),
            Pendente::Nova => self.nova_suite(ui),
            Pendente::Fechar => {
                if let Some(janela) = ui.find_path("frmPrincipal") {
                    ui.poster().post(move |ui| {
                        ui.close(janela);
                    });
                }
            }
            _ => {}
        }
    }

    // Esconde a barra e devolve os textos dos botões (o conflito troca)
    fn esconder_barra(&mut self, ui: &mut Ui) {
        self.pnlSujo.set_visible(ui, false);
        self.btnSujoSalvar.set_text(ui, "Salvar");
        self.btnSujoDescartar.set_text(ui, "Descartar");
        self.btnSujoCancelar.set_text(ui, "Cancelar");
        self.btnSujoDescartar.set_visible(ui, true);
        self.btnSujoCancelar.set_visible(ui, true);
        self.lblSujo.set_hint(ui, String::new());
        let texto = self.memSuite.text(ui);
        self.conferir_editor(ui, &texto);
    }

    // Mostra a barra com a pergunta e os textos dos três botões
    fn mostrar_barra(&mut self, ui: &mut Ui, texto: String, botoes: [&str; 3], pendente: Pendente) {
        self.lblSujo.set_text(ui, texto);
        self.btnSujoSalvar.set_text(ui, botoes[0]);
        self.btnSujoDescartar.set_text(ui, botoes[1]);
        self.btnSujoCancelar.set_text(ui, botoes[2]);
        self.btnSujoDescartar.set_visible(ui, !botoes[1].is_empty());
        self.btnSujoCancelar.set_visible(ui, !botoes[2].is_empty());
        // O texto inteiro fica na dica (a barra pode cortar numa janela estreita)
        self.lblSujo.set_hint(ui, self.lblSujo.text(ui));
        self.pnlSujo.set_visible(ui, true);
        // Com a pergunta aberta, o Salvar espera (QA r7: ficava habilitado e não fazia nada)
        self.btnSalvar.set_enabled(ui, false);
        self.data.pendente = Some(pendente);
    }

    // O relatório já existe: Sobrescrever ou Cancelar
    pub(super) fn perguntar_sobrescrever(&mut self, ui: &mut Ui, texto: String, destino: PathBuf) {
        self.mostrar_barra(ui, texto, ["Sobrescrever", "", "Cancelar"], Pendente::Sobrescrever(destino));
    }

    // O próximo rascunho órfão da pasta (um por vez; "Depois" para de perguntar até reabrir)
    pub(super) fn oferecer_orfao(&mut self, ui: &mut Ui) {
        if self.data.pendente.is_some() || self.data.orfaos_adiados {
            return;
        }
        let Some(pasta) = self.data.pasta.clone() else { return };
        let Some((origem, _)) = rascunho::orfaos(&pasta).into_iter().next() else { return };
        let nome = origem.file_name().unwrap_or_default().to_string_lossy().to_string();
        let texto = format!("Há um rascunho de \"{nome}\", que não existe mais. Recuperar como nova suíte?");
        self.mostrar_barra(ui, texto, ["Recuperar", "Descartar", "Depois"], Pendente::Orfao(origem));
    }

    // A resposta ao rascunho órfão: recupera num arquivo novo, apaga (a pedido) ou deixa para depois
    fn decidir_orfao(&mut self, ui: &mut Ui, decisao: Decisao, origem: PathBuf) {
        self.esconder_barra(ui);
        match decisao {
            Decisao::Salvar => {
                let Some(pasta) = self.data.pasta.clone() else { return };
                let texto = rascunho::orfaos(&pasta).into_iter().find(|(o, _)| *o == origem).map(|(_, t)| t).unwrap_or_default();
                let dentro = origem.parent().filter(|d| d.is_dir() && d.starts_with(&pasta)).map(Path::to_path_buf).unwrap_or(pasta);
                let base = origem.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "recuperada".into());
                let destino = livre(&dentro, &base);
                if let Err(e) = std::fs::write(&destino, &texto) {
                    crate::compartilhado::avisos::erro(ui, "Rascunho não recuperado", &crate::compartilhado::arquivo::erro_gravacao(&e, &destino.to_string_lossy()));
                    return;
                }
                rascunho::apagar(&origem);
                self.recarregar(ui, None);
                if let Some(i) = self.data.suites.iter().position(|s| s.arquivo == destino) {
                    self.abrir_suite(ui, i, None);
                }
                crate::compartilhado::avisos::sucesso(ui, "Rascunho recuperado", &suite::nome_do_arquivo(&destino));
            }
            Decisao::Descartar => rascunho::apagar(&origem),
            Decisao::Cancelar => self.data.orfaos_adiados = true,
        }
        self.oferecer_orfao(ui);
    }

    // O rascunho recuperado foi escrito sobre outra versão do arquivo
    fn mostrar_conflito_rascunho(&mut self, ui: &mut Ui) {
        let nome = self.data.aberta.as_ref().map(|a| suite::nome_do_arquivo(a)).unwrap_or_default();
        let texto = format!("\"{nome}\" mudou no disco depois do rascunho. Manter, usar o disco ou comparar?");
        self.mostrar_barra(ui, texto, ["Manter rascunho", "Usar o disco", "Comparar"], Pendente::ConflitoRascunho);
    }

    // A resposta ao rascunho sobre um disco mudado
    fn decidir_conflito_rascunho(&mut self, ui: &mut Ui, decisao: Decisao) {
        let Some(arquivo) = self.data.aberta.clone() else { return self.esconder_barra(ui) };
        let disco = std::fs::read_to_string(&arquivo).unwrap_or_default();
        match decisao {
            // Manter: o editor fica com o rascunho (sujo); o Salvar grava sem perguntar de novo
            Decisao::Salvar => {
                self.data.texto_salvo = disco.clone();
                let texto = self.memSuite.text(ui);
                rascunho::gravar(&arquivo, &texto, &disco);
            }
            Decisao::Descartar => {
                self.carregar_buffer(ui, disco);
                rascunho::apagar(&arquivo);
            }
            // Comparar: diz onde os dois diferem e a pergunta continua
            Decisao::Cancelar => {
                let texto = self.memSuite.text(ui);
                let nome = suite::nome_do_arquivo(&arquivo);
                let resumo = comparar(&texto, &disco);
                self.mostrar_barra(ui, format!("\"{nome}\": {resumo}"), ["Manter rascunho", "Usar o disco", ""], Pendente::ConflitoRascunho);
                return;
            }
        }
        self.esconder_barra(ui);
        self.conferir_editor(ui, &self.memSuite.text(ui));
    }

    // A suíte aberta e suja sumiu do disco (apagada, ou renomeada para `novo`)
    fn mostrar_sumiu(&mut self, ui: &mut Ui, novo: Option<PathBuf>) {
        let nome = self.data.aberta.as_ref().map(|a| suite::nome_do_arquivo(a)).unwrap_or_default();
        let (texto, segundo) = match &novo {
            Some(n) => (format!("\"{nome}\" foi renomeada por fora para \"{}\". Salvar como novo ou seguir o novo nome?", suite::nome_do_arquivo(n)), "Seguir o novo nome"),
            None => (format!("\"{nome}\" foi apagada por fora. Salvar como novo (recria) ou descartar?"), "Descartar"),
        };
        self.mostrar_barra(ui, texto, ["Salvar como novo", segundo, "Cancelar"], Pendente::Sumiu(novo));
    }

    // A resposta à suíte que sumiu
    fn decidir_sumiu(&mut self, ui: &mut Ui, decisao: Decisao, novo: Option<PathBuf>) {
        let Some(arquivo) = self.data.aberta.clone() else { return self.esconder_barra(ui) };
        match decisao {
            Decisao::Cancelar => {}
            // Recria o arquivo de antes com o editor
            Decisao::Salvar => {
                if !self.salvar_com(ui, true) {
                    self.data.pendente.get_or_insert(Pendente::Sumiu(novo));
                    return;
                }
            }
            // Renomeada: o buffer passa a ser o arquivo novo (o editor continua sujo)
            Decisao::Descartar if novo.is_some() => {
                let novo = novo.unwrap();
                rascunho::apagar(&arquivo);
                let texto = self.memSuite.text(ui);
                rascunho::gravar(&novo, &texto, &self.data.texto_salvo);
                self.data.aberta = Some(novo);
                self.selecionar_aberta(ui);
                self.conferir_editor(ui, &texto);
            }
            // Apagada: o editor larga o texto e abre outra suíte
            Decisao::Descartar => {
                rascunho::apagar(&arquivo);
                self.data.sujo = false;
                self.data.aberta = None;
                self.esconder_barra(ui);
                self.recarregar(ui, None);
                return;
            }
        }
        self.esconder_barra(ui);
        self.mostrar_estado(ui);
    }

    // O arquivo aberto mudou no disco com o editor sujo: Sobrescrever, Recarregar ou Cancelar
    fn mostrar_conflito(&mut self, ui: &mut Ui) {
        let nome = self.data.aberta.as_ref().map(|a| suite::nome_do_arquivo(a)).unwrap_or_default();
        self.lblSujo.set_text(ui, format!("\"{nome}\" mudou no disco (outro programa). Sobrescrever com o editor, recarregar do disco ou cancelar?"));
        self.btnSujoSalvar.set_text(ui, "Sobrescrever");
        self.btnSujoDescartar.set_text(ui, "Recarregar");
        self.pnlSujo.set_visible(ui, true);
        self.data.pendente = Some(Pendente::Conflito);
        // Com a barra do conflito aberta, o Salvar espera a resposta (QA r8)
        self.btnSalvar.set_enabled(ui, false);
    }

    // A resposta ao conflito com o disco
    fn decidir_conflito(&mut self, ui: &mut Ui, decisao: Decisao) {
        let Some(arquivo) = self.data.aberta.clone() else { return self.esconder_barra(ui) };
        let disco = std::fs::read_to_string(&arquivo).unwrap_or_default();
        match decisao {
            Decisao::Cancelar => {}
            Decisao::Salvar => {
                // Sobrescrever: o que está no disco passa a ser a base, e o editor grava
                self.data.texto_salvo = disco;
                if !self.salvar(ui) {
                    self.data.pendente = Some(Pendente::Conflito);
                    return;
                }
            }
            Decisao::Descartar => {
                self.carregar_buffer(ui, disco);
                rascunho::apagar(&arquivo);
            }
        }
        self.esconder_barra(ui);
    }

    // O timer: a pasta mudou por fora? Relê a lista; o buffer limpo segue o disco, o sujo pergunta
    pub(super) fn conferir_disco(&mut self, ui: &mut Ui) {
        if self.data.cancelar.is_some() || self.data.pendente.is_some() {
            return;
        }
        let Some(pasta) = self.data.pasta.clone() else { return };
        let agora = assinatura(&pasta);
        if agora == self.data.assinatura {
            return;
        }
        // A suíte aberta sumiu: renomeada (um arquivo novo com o mesmo texto) ou apagada (QA r6)
        if let Some(aberta) = self.data.aberta.clone()
            && !aberta.exists()
        {
            let antes: Vec<&PathBuf> = self.data.assinatura.iter().map(|(a, _, _)| a).collect();
            let base = normalizar(&self.data.texto_salvo);
            let novo = agora
                .iter()
                .map(|(a, _, _)| a)
                .find(|a| !antes.contains(a) && std::fs::read_to_string(a).is_ok_and(|t| normalizar(&t) == base))
                .cloned();
            let nome = suite::nome_do_arquivo(&aberta);
            if self.data.sujo {
                self.recarregar(ui, None);
                self.mostrar_sumiu(ui, novo);
                return;
            }
            match novo {
                Some(n) => {
                    self.data.aberta = Some(n.clone());
                    crate::compartilhado::avisos::aviso(ui, "Suíte renomeada por fora", &format!("\"{nome}\" → \"{}\"", suite::nome_do_arquivo(&n)));
                }
                None => crate::compartilhado::avisos::aviso(ui, "Suíte apagada por fora", &nome),
            }
            self.recarregar(ui, None);
            return;
        }
        self.recarregar(ui, None);
        let Some(arquivo) = self.data.aberta.clone() else { return };
        let Ok(disco) = std::fs::read_to_string(&arquivo) else { return };
        if normalizar(&disco) == normalizar(&self.data.texto_salvo) {
            return;
        }
        if self.data.sujo {
            self.mostrar_conflito(ui);
        } else {
            self.carregar_buffer(ui, disco);
            crate::compartilhado::avisos::sucesso(ui, "Recarregada do disco", &suite::nome_do_arquivo(&arquivo));
        }
    }
    // #endregion

    // #region Editor (gravar)

    // Diz se o YAML do editor é uma suíte válida (e onde está o erro)
    pub(super) fn conferir_editor(&mut self, ui: &mut Ui, texto: &str) {
        let nome = self.data.aberta.as_ref().map(|a| suite::nome_do_arquivo(a)).unwrap_or_default();
        // "não salvo" vai na frente: um corte no fim não o esconde (QA r8)
        let marca = if self.data.sujo { "não salvo · " } else { "" };
        if let Some((arquivo, aviso)) = &self.data.aviso_import
            && self.data.aberta.as_ref() == Some(arquivo)
            && !self.data.sujo
        {
            self.rotulo_editor(ui, aviso.clone());
            self.btnSalvar.set_enabled(ui, false);
            return;
        }
        match suite::ler_texto(texto, &nome) {
            Ok(s) => {
                // Só os casos ([antes]/[depois] não contam, como no resumo)
                let n = s.casos.len();
                self.rotulo_editor(ui, format!("✓ {marca}{} · {}", s.nome.if_empty(&nome), crate::compartilhado::texto::plural(n, "caso", "casos")));
            }
            Err(e) => {
                // A mensagem inteira na dica; o rótulo leva o que couber (QA r7/r8)
                self.rotulo_editor(ui, format!("✗ {marca}{e}"));
            }
        }
        if self.data.aviso_rascunho && self.data.sujo {
            let atual = self.data.rotulo_editor.clone();
            self.rotulo_editor(ui, format!("↺ Rascunho recuperado (o app fechou sem salvar) · {atual}"));
        }
        // Com uma pergunta da barra aberta, o Salvar espera a resposta
        let esperando = matches!(self.data.pendente, Some(Pendente::Conflito | Pendente::ConflitoRascunho | Pendente::Sumiu(_) | Pendente::Orfao(_) | Pendente::Sobrescrever(_)));
        self.btnSalvar.set_enabled(ui, self.data.sujo && !esperando);
    }

    // Grava o editor no arquivo da suíte; YAML inválido não grava (devolve se gravou)
    pub(super) fn salvar(&mut self, ui: &mut Ui) -> bool {
        // Com a pergunta do rascunho ou da suíte sumida aberta, o Salvar espera a resposta
        if matches!(self.data.pendente, Some(Pendente::Conflito | Pendente::ConflitoRascunho | Pendente::Sumiu(_) | Pendente::Orfao(_))) {
            crate::compartilhado::avisos::aviso(ui, "Responda a barra acima primeiro", "a suíte é gravada depois da resposta");
            return false;
        }
        self.salvar_com(ui, false)
    }

    // Grava; `recriar` permite gravar a suíte que sumiu do disco (sem isso, pergunta antes)
    fn salvar_com(&mut self, ui: &mut Ui, recriar: bool) -> bool {
        // Só no arquivo do buffer (nunca no que estiver na mesma posição da lista)
        let Some(arquivo) = self.data.aberta.clone() else { return true };
        let texto = self.memSuite.text(ui);
        // Apagada ou renomeada por fora: pergunta antes de recriar (renomear duplicava)
        if !recriar && !arquivo.exists() && self.data.pendente.is_none() {
            self.data.assinatura.retain(|(a, _, _)| a != &arquivo);
            self.data.assinatura.push((arquivo.clone(), None, 0));
            if let Some(p) = self.data.pasta.clone() {
                let agora = assinatura(&p);
                let antes: Vec<PathBuf> = self.data.assinatura.iter().map(|(a, _, _)| a.clone()).collect();
                let base = normalizar(&self.data.texto_salvo);
                let novo = agora.iter().map(|(a, _, _)| a).find(|a| !antes.contains(a) && std::fs::read_to_string(a).is_ok_and(|t| normalizar(&t) == base)).cloned();
                self.mostrar_sumiu(ui, novo);
            }
            return false;
        }
        // Outro programa mudou o arquivo desde que abriu: não grava por cima sem perguntar
        if let Ok(disco) = std::fs::read_to_string(&arquivo)
            && normalizar(&disco) != normalizar(&self.data.texto_salvo)
        {
            self.mostrar_conflito(ui);
            return false;
        }
        if let Err(e) = suite::ler_texto(&texto, &suite::nome_do_arquivo(&arquivo)) {
            crate::compartilhado::avisos::erro(ui, "A suíte não foi salva", &e);
            return false;
        }
        if let Err(e) = std::fs::write(&arquivo, &texto) {
            crate::compartilhado::avisos::erro(ui, "A suíte não foi salva", &crate::compartilhado::arquivo::erro_gravacao(&e, &arquivo.to_string_lossy()));
            return false;
        }
        self.data.sujo = false;
        self.data.texto_salvo = texto.clone();
        rascunho::apagar(&arquivo);
        // Gravado, o rascunho virou o arquivo: o aviso não volta na próxima edição (QA r8)
        self.data.aviso_rascunho = false;
        // Relê a pasta inteira: a suíte recriada volta à árvore e ao Rodar (QA r6)
        self.recarregar(ui, None);
        self.conferir_editor(ui, &texto);
        crate::compartilhado::avisos::sucesso(ui, "Salvo", &arquivo.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default());
        true
    }
    // #endregion

    // #region Criar e importar
    // Uma suíte nova (exemplo comentado) na pasta
    pub(super) fn nova_suite(&mut self, ui: &mut Ui) {
        let Some(pasta) = self.data.pasta.clone() else { return };
        if !self.pedir_se_sujo(ui, Pendente::Nova) {
            return;
        }
        if self.clique_repetido(ui) {
            return;
        }
        let arquivo = livre(&self.pasta_de_gravar(&pasta), "nova-suite");
        if let Err(e) = std::fs::write(&arquivo, EXEMPLO) {
            crate::compartilhado::avisos::erro(ui, "Nova suíte", &crate::compartilhado::arquivo::erro_gravacao(&e, &arquivo.to_string_lossy()));
            return;
        }
        self.recarregar(ui, Some(arquivo));
    }

    // OpenAPI/Swagger, Postman/Insomnia ou curl → suíte nova na pasta
    pub(super) fn importar(&mut self, ui: &mut Ui, origem: PathBuf) {
        let Some(pasta) = self.data.pasta.clone() else { return };
        if !self.pedir_se_sujo(ui, Pendente::Importar(origem.clone())) {
            return;
        }
        if self.clique_repetido(ui) {
            return;
        }
        let texto = match std::fs::read_to_string(&origem) {
            Ok(t) => t,
            // Com o caminho (QA r7: só "o arquivo não existe")
            Err(e) => return self.importar_falhou(ui, &format!("{}: {}", crate::compartilhado::texto::caminho(&origem.display().to_string()), crate::compartilhado::arquivo::erro(&e))),
        };
        let (suite, avisos) = match importacao::importar(&texto) {
            Ok(s) => s,
            Err(e) => return self.importar_falhou(ui, &e),
        };
        let base = nome_seguro(if suite.nome.is_empty() { "importada" } else { &suite.nome });
        let arquivo = livre(&self.pasta_de_gravar(&pasta), &base);
        let gravado = suite::escrever(&suite).and_then(|t| std::fs::write(&arquivo, t).map_err(|e| crate::compartilhado::arquivo::erro_gravacao(&e, &arquivo.to_string_lossy())));
        match gravado {
            Ok(()) => {
                let resumo = format!("{} em {}", crate::compartilhado::texto::plural(suite.casos.len(), "caso", "casos"), arquivo.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default());
                crate::compartilhado::avisos::sucesso(ui, "Importado", &resumo);
                // O que falta preencher fica à vista no editor (o toast some)
                self.data.aviso_import = (!avisos.is_empty()).then(|| (arquivo.clone(), format!("⚠ Importado: {resumo}. {}", avisos.join(" "))));
                self.recarregar(ui, Some(arquivo));
            }
            Err(e) => self.importar_falhou(ui, &e),
        }
    }

    // A pasta onde Suíte e Importar gravam: a da suíte aberta (as outras estão lá, como em
    // testes-api/), senão a escolhida
    fn pasta_de_gravar(&self, pasta: &Path) -> PathBuf {
        self.data
            .aberta
            .as_ref()
            .and_then(|a| a.parent())
            .filter(|p| p.starts_with(pasta))
            .map(Path::to_path_buf)
            .unwrap_or_else(|| pasta.to_path_buf())
    }

    // O 2º clique de um clique duplo (menos de 700 ms depois do arquivo criado) é ignorado
    fn clique_repetido(&mut self, ui: &Ui) -> bool {
        let agora = ui.time();
        if self.data.ultima_criacao.is_some_and(|t| agora - t < 0.7) {
            return true;
        }
        self.data.ultima_criacao = Some(agora);
        false
    }

    // O import falhou: o aviso, e o rótulo do editor volta a falar do editor (não do import anterior)
    fn importar_falhou(&mut self, ui: &mut Ui, erro: &str) {
        crate::compartilhado::avisos::erro(ui, "Importar", erro);
        self.data.aviso_import = None;
        let texto = self.memSuite.text(ui);
        self.conferir_editor(ui, &texto);
    }
    // #endregion
}

// #region Auxiliares
// Onde o rascunho e o disco diferem: quantas linhas e a primeira, com os dois lados
fn comparar(rascunho: &str, disco: &str) -> String {
    let (a, b): (Vec<&str>, Vec<&str>) = (rascunho.lines().collect(), disco.lines().collect());
    let total = a.len().max(b.len());
    let diferentes: Vec<usize> = (0..total).filter(|&i| a.get(i) != b.get(i)).collect();
    let Some(&i) = diferentes.first() else { return "o texto é o mesmo".into() };
    let lado = |l: Option<&&str>| l.map(|t| crate::compartilhado::texto::encurtar(t.trim(), 24)).unwrap_or_else(|| "(sem linha)".into());
    format!(
        "{} diferente(s); linha {}: rascunho «{}» · disco «{}»",
        crate::compartilhado::texto::plural(diferentes.len(), "linha", "linhas"),
        i + 1,
        lado(a.get(i)),
        lado(b.get(i))
    )
}

// O texto para comparar com o disco: fins de linha \r\n viram \n e o fim em branco não conta
pub(super) fn normalizar(texto: &str) -> String {
    // Só as quebras de linha do fim saem: espaço no fim é mudança (QA r7: não marcava sujo)
    texto.replace("\r\n", "\n").trim_end_matches('\n').to_string()
}

// Os arquivos de suíte da pasta com data e tamanho (muda quando outro programa grava)
fn assinatura(pasta: &Path) -> Vec<(PathBuf, Option<std::time::SystemTime>, u64)> {
    suite::arquivos_da_pasta(pasta)
        .unwrap_or_default()
        .into_iter()
        .map(|a| {
            let m = std::fs::metadata(&a).ok();
            let quando = m.as_ref().and_then(|m| m.modified().ok());
            let tamanho = m.map(|m| m.len()).unwrap_or(0);
            (a, quando, tamanho)
        })
        .collect()
}

/// A suíte que o botão "Suíte" cria.
const EXEMPLO: &str = "# Uma suíte de testes de API (veja docs/testes-api.md)\nnome: Nova suíte\nambientes:\n    dev: { base: http://127.0.0.1:3333 }\ncasos:\n    - nome: Responde\n      pedido: { url: \"{{base}}/\" }\n      espera:\n          status: 2xx\n          tempo_max_ms: 1000\n";

// Um arquivo que ainda não existe na pasta (base.yaml, base-2.yaml…)
fn livre(pasta: &Path, base: &str) -> PathBuf {
    let mut n = 1;
    loop {
        let nome = if n == 1 { format!("{base}.yaml") } else { format!("{base}-{n}.yaml") };
        let a = pasta.join(nome);
        if !a.exists() {
            return a;
        }
        n += 1;
    }
}

// "API de Animais" → "api-de-animais"
fn nome_seguro(nome: &str) -> String {
    let s: String = nome
        .to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect();
    let s = s.split('-').filter(|p| !p.is_empty()).collect::<Vec<_>>().join("-");
    if s.is_empty() { "suite".into() } else { s }
}

/// `if_empty`: o texto ou, vazio, a alternativa.
trait SeVazio {
    fn if_empty<'a>(&'a self, outro: &'a str) -> &'a str;
}

impl SeVazio for String {
    // O texto ou a alternativa quando vazio
    fn if_empty<'a>(&'a self, outro: &'a str) -> &'a str {
        if self.trim().is_empty() { outro } else { self }
    }
}
// #endregion
