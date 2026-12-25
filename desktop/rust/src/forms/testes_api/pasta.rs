//! Pasta e editor, Testes de API: carregar as suítes, abrir no editor, salvar, criar e importar.

#[allow(unused_imports)]
use super::*;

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
        self.data.caso = None;
        self.data.sujo = false;
        self.data.execucao = None;
        self.recarregar(ui, None);
        self.limpar_resultado(ui);
    }

    // Lê de novo as suítes da pasta e reabre `abrir` (o arquivo)
    pub(super) fn recarregar(&mut self, ui: &mut Ui, abrir: Option<PathBuf>) {
        let Some(pasta) = self.data.pasta.clone() else { return };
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
            self.data.aberta = Some(arquivo);
            self.carregar_buffer(ui, texto);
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
        match decisao {
            Decisao::Cancelar => {
                self.pnlSujo.set_visible(ui, false);
                self.selecionar_aberta(ui);
                return;
            }
            Decisao::Salvar if !self.salvar(ui) => {
                // YAML inválido: não grava, a barra continua e a ação espera
                self.data.pendente = Some(acao);
                return;
            }
            Decisao::Salvar => {}
            Decisao::Descartar => {
                let texto = self.data.texto_salvo.clone();
                self.carregar_buffer(ui, texto);
            }
        }
        self.pnlSujo.set_visible(ui, false);
        match acao {
            Pendente::AbrirSuite(a, caso) => {
                if let Some(i) = self.data.suites.iter().position(|s| s.arquivo == a) {
                    self.abrir_suite(ui, i, caso);
                }
            }
            Pendente::AbrirPasta(p) => self.abrir_pasta(ui, p),
            Pendente::Importar(a) => self.importar(ui, a),
            Pendente::Nova => self.nova_suite(ui),
        }
    }
    // #endregion

    // #region Editor (gravar)

    // Diz se o YAML do editor é uma suíte válida (e onde está o erro)
    pub(super) fn conferir_editor(&mut self, ui: &mut Ui, texto: &str) {
        let nome = self.data.aberta.as_ref().map(|a| suite::nome_do_arquivo(a)).unwrap_or_default();
        let marca = if self.data.sujo { " · não salvo" } else { "" };
        if let Some((arquivo, aviso)) = &self.data.aviso_import
            && self.data.aberta.as_ref() == Some(arquivo)
            && !self.data.sujo
        {
            self.lblEditor.set_text(ui, aviso.clone());
            self.btnSalvar.set_enabled(ui, false);
            return;
        }
        match suite::ler_texto(texto, &nome) {
            Ok(s) => {
                // Só os casos ([antes]/[depois] não contam, como no resumo)
                let n = s.casos.len();
                self.lblEditor.set_text(ui, format!("✓ {} · {}{marca}", s.nome.if_empty(&nome), crate::compartilhado::texto::plural(n, "caso", "casos")));
            }
            Err(e) => self.lblEditor.set_text(ui, format!("✗ {}{marca}", crate::compartilhado::texto::encurtar(&e, 160))),
        }
        self.btnSalvar.set_enabled(ui, self.data.sujo);
    }

    // Grava o editor no arquivo da suíte; YAML inválido não grava (devolve se gravou)
    pub(super) fn salvar(&mut self, ui: &mut Ui) -> bool {
        // Só no arquivo do buffer (nunca no que estiver na mesma posição da lista)
        let Some(arquivo) = self.data.aberta.clone() else { return true };
        let texto = self.memSuite.text(ui);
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
        if let Some(c) = self.data.suites.iter_mut().find(|c| c.arquivo == arquivo) {
            c.suite = suite::ler_arquivo(&arquivo);
        }
        self.preencher_ambientes(ui);
        self.redesenhar_suites(ui);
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
        let arquivo = livre(&pasta, "nova-suite");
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
        let texto = match std::fs::read_to_string(&origem) {
            Ok(t) => t,
            Err(e) => return self.importar_falhou(ui, &crate::compartilhado::arquivo::erro(&e)),
        };
        let (suite, avisos) = match importacao::importar(&texto) {
            Ok(s) => s,
            Err(e) => return self.importar_falhou(ui, &e),
        };
        let base = nome_seguro(if suite.nome.is_empty() { "importada" } else { &suite.nome });
        let arquivo = livre(&pasta, &base);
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
