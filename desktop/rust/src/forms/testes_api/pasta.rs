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

impl FrmTestesApi {
    // #region Carregar
    // Abre a pasta: lê as suítes, monta a árvore e os ambientes
    pub(super) fn abrir_pasta(&mut self, ui: &mut Ui, pasta: PathBuf) {
        if self.data.cancelar.is_some() {
            crate::compartilhado::avisos::erro(ui, "Testes de API", "Espere a execução terminar (ou cancele) para trocar de pasta.");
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
        let indice = abrir.and_then(|a| self.data.suites.iter().position(|s| s.arquivo == a));
        match indice {
            Some(i) => self.abrir_suite(ui, i, None),
            None if !self.data.suites.is_empty() && self.data.aberta.is_none() => self.abrir_suite(ui, 0, None),
            None => {}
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
        if self.data.aberta != Some(i) && self.data.sujo && !self.salvar(ui) {
            return;
        }
        let Some(c) = self.data.suites.get(i) else { return };
        if self.data.aberta != Some(i) {
            let texto = std::fs::read_to_string(&c.arquivo).unwrap_or_default();
            self.data.texto_salvo = texto.clone();
            self.memSuite.set_text(ui, texto.clone());
            self.data.sujo = false;
            self.data.aberta = Some(i);
            self.conferir_editor(ui, &texto);
        }
        self.data.caso = caso;
        self.tabConteudo.set_tab_index(ui, 0);
        self.mostrar_estado(ui);
    }

    // Diz se o YAML do editor é uma suíte válida (e onde está o erro)
    pub(super) fn conferir_editor(&mut self, ui: &mut Ui, texto: &str) {
        let nome = self.data.aberta.and_then(|i| self.data.suites.get(i)).map(|c| suite::nome_do_arquivo(&c.arquivo)).unwrap_or_default();
        let marca = if self.data.sujo { " · não salvo" } else { "" };
        match suite::ler_texto(texto, &nome) {
            Ok(s) => {
                let n = s.antes.len() + s.casos.len() + s.depois.len();
                self.lblEditor.set_text(ui, format!("✓ {} · {}{marca}", s.nome.if_empty(&nome), crate::compartilhado::texto::plural(n, "caso", "casos")));
            }
            Err(e) => self.lblEditor.set_text(ui, format!("✗ {}{marca}", crate::compartilhado::texto::encurtar(&e, 160))),
        }
        self.btnSalvar.set_enabled(ui, self.data.sujo);
    }

    // Grava o editor no arquivo da suíte; YAML inválido não grava (devolve se gravou)
    pub(super) fn salvar(&mut self, ui: &mut Ui) -> bool {
        let Some(i) = self.data.aberta else { return true };
        let Some(arquivo) = self.data.suites.get(i).map(|c| c.arquivo.clone()) else { return true };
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
        self.data.suites[i].suite = suite::ler_arquivo(&arquivo);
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
        let texto = match std::fs::read_to_string(&origem) {
            Ok(t) => t,
            Err(e) => {
                crate::compartilhado::avisos::erro(ui, "Importar", &crate::compartilhado::arquivo::erro(&e));
                return;
            }
        };
        let suite = match converter(&texto) {
            Ok(s) => s,
            Err(e) => {
                crate::compartilhado::avisos::erro(ui, "Importar", &e);
                return;
            }
        };
        let base = nome_seguro(if suite.nome.is_empty() { "importada" } else { &suite.nome });
        let arquivo = livre(&pasta, &base);
        let gravado = suite::escrever(&suite).and_then(|t| std::fs::write(&arquivo, t).map_err(|e| crate::compartilhado::arquivo::erro_gravacao(&e, &arquivo.to_string_lossy())));
        match gravado {
            Ok(()) => {
                crate::compartilhado::avisos::sucesso(ui, "Importado", &format!("{} em {}", crate::compartilhado::texto::plural(suite.casos.len(), "caso", "casos"), arquivo.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()));
                self.recarregar(ui, Some(arquivo));
            }
            Err(e) => crate::compartilhado::avisos::erro(ui, "Importar", &e),
        }
    }
    // #endregion
}

// #region Auxiliares
/// A suíte que o botão "Suíte" cria.
const EXEMPLO: &str = "# Uma suíte de testes de API (veja docs/testes-api.md)\nnome: Nova suíte\nambientes:\n    dev: { base: http://127.0.0.1:3333 }\ncasos:\n    - nome: Responde\n      pedido: { url: \"{{base}}/\" }\n      espera:\n          status: 2xx\n          tempo_max_ms: 1000\n";

// O texto vira suíte: OpenAPI, depois coleção, depois curl (um caso)
fn converter(texto: &str) -> Result<suite::Suite, String> {
    let t = texto.trim_start();
    if t.starts_with("curl") {
        let caso = importacao::de_curl(t)?;
        return Ok(suite::Suite { nome: "Importada do curl".into(), casos: vec![caso], ..Default::default() });
    }
    let openapi = importacao::de_openapi(texto);
    if let Ok(s) = openapi {
        return Ok(s);
    }
    importacao::de_colecao(texto).map_err(|e| match openapi {
        Err(o) if o.contains("Não é um OpenAPI") => e,
        Err(o) => o,
        Ok(_) => e,
    })
}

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
