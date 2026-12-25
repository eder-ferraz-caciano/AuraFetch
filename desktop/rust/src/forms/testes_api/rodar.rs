//! Execução, Testes de API: roda em segundo plano, mostra o andamento e o resultado, grava o
//! histórico e salva os relatórios.

#[allow(unused_imports)]
use super::*;

use crate::modulos::testes_api::execucao::{self, Entrada, Opcoes};
use crate::modulos::testes_api::{relatorio, suite, variaveis};

/// O que rodar: tudo, uma suíte ou um caso dela.
#[derive(Debug, Clone, Default)]
pub struct Pedido {
    pub suite: Option<usize>,
    pub caso: Option<String>,
    pub atualizar_snapshots: bool,
}

impl FrmTestesApi {
    // #region Rodar
    // Salva o editor (se mudou), monta as entradas e roda em segundo plano
    pub(super) fn rodar(&mut self, ui: &mut Ui, pedido: Pedido) {
        if self.data.cancelar.is_some() {
            return;
        }
        if self.data.sujo && !self.salvar(ui) {
            return;
        }
        let entradas: Vec<Entrada> = self
            .data
            .suites
            .iter()
            .enumerate()
            .filter(|(i, _)| pedido.suite.is_none_or(|s| s == *i))
            .filter_map(|(_, c)| c.suite.as_ref().ok().map(|s| Entrada { suite: s.clone(), arquivo: Some(c.arquivo.clone()) }))
            .collect();
        let ilegiveis = self.data.suites.iter().filter(|c| c.suite.is_err()).count();
        if entradas.is_empty() {
            let texto = if ilegiveis > 0 { "As suítes têm erro de YAML: abra-as para ver onde." } else { "Não há suítes para rodar." };
            crate::compartilhado::avisos::erro(ui, "Testes de API", texto);
            return;
        }
        let cancelar = Arc::new(AtomicBool::new(false));
        let forcar = Arc::new(AtomicBool::new(false));
        let opcoes = Opcoes {
            ambiente: self.ambiente(ui),
            paralelo: if self.chkParalelo.checked(ui) { 4 } else { 1 },
            parar_na_falha: self.chkPararNaFalha.checked(ui),
            atualizar_snapshots: pedido.atualizar_snapshots,
            so_caso: pedido.caso.clone(),
            interromper: cancelar.clone(),
            cancelar: forcar.clone(),
        };
        self.data.ultimo_pedido = Some(Pedido { atualizar_snapshots: false, ..pedido });
        self.data.cancelar = Some(cancelar);
        self.data.forcar = Some(forcar);
        self.data.geracao += 1;
        let geracao = self.data.geracao;
        let andamento = Arc::new(Mutex::new(Vec::new()));
        self.data.andamento = andamento.clone();
        // A execução anterior sai da tela: o que aparece agora é desta
        self.limpar_resultado(ui);
        self.data.execucao = None;
        self.lblResumo.set_text(ui, "Rodando…");
        self.tmrExecucao.set_enabled(ui, true);
        self.mostrar_estado(ui);
        let dono = self.form.id();
        ui.background(
            dono,
            move || {
                let anotar = move |suite: &str, c: &ResultadoCaso| {
                    if let Ok(mut l) = andamento.lock() {
                        l.push((suite.to_string(), c.clone()));
                    }
                };
                let e = execucao::rodar(entradas, &opcoes, &variaveis::segredo_do_chaveiro, &anotar);
                // O histórico grava na thread (é disco)
                if let Ok(p) = historico::pasta_padrao() {
                    historico::gravar(&p, &e).ok();
                }
                e
            },
            move |ui, e| {
                ui.with_form::<FrmTestesApi>(dono, move |form, ui| {
                    if form.data.geracao != geracao {
                        return;
                    }
                    form.data.cancelar = None;
                    form.data.forcar = None;
                    form.tmrExecucao.set_enabled(ui, false);
                    let passou = e.passou();
                    let resumo = resumo(&e);
                    form.mostrar_resultado(ui, e);
                    form.mostrar_historico(ui);
                    form.tabConteudo.set_tab_index(ui, 1);
                    // O resumo já está na faixa da tela; o toast vermelho cobria o detalhe (QA r4):
                    // fica só o de sucesso, curto
                    if passou {
                        crate::compartilhado::avisos::sucesso(ui, "Testes de API", &resumo);
                    }
                });
            },
        );
    }

    // O andamento durante a execução
    pub(super) fn mostrar_andamento(&mut self, ui: &mut Ui) {
        let Ok(l) = self.data.andamento.lock() else { return };
        let (ok, falhas) = l.iter().fold((0, 0), |(o, f), (_, c)| if c.passou { (o + 1, f) } else if c.pulado.is_none() { (o, f + 1) } else { (o, f) });
        let ultimo = l.last().map(|(s, c)| format!(" · {s} › {}", c.nome)).unwrap_or_default();
        let texto = format!("Rodando… {} casos (✓ {ok}  ✗ {falhas}){ultimo}", l.len());
        drop(l);
        self.lblResumo.set_text(ui, texto);
    }
    // #endregion

    // #region Resultado
    // Mostra a execução: árvores, resumo e o primeiro caso que falhou
    pub(super) fn mostrar_resultado(&mut self, ui: &mut Ui, e: Execucao) {
        self.lblResumo.set_text(ui, resumo(&e));
        let nos = exibicao::arvore_resultado(&e);
        let primeira_falha = e.suites.iter().enumerate().find_map(|(si, s)| {
            if s.erro.is_some() {
                return Some(format!("{si}/erro"));
            }
            s.casos.iter().position(|c| !c.passou && c.pulado.is_none()).map(|ci| format!("{si}/{ci}"))
        });
        let detalhe = primeira_falha.as_deref().map(|d| exibicao::detalhe(&e, d)).unwrap_or_else(|| relatorio::texto(&e, false));
        if let Some(t) = ui.get_mut::<TreeView>(self.trvResultado.id()) {
            t.set_nodes(nos);
        }
        self.memDetalhe.set_text(ui, detalhe);
        self.data.execucao = Some(e);
        self.redesenhar_suites(ui);
        self.mostrar_estado(ui);
    }

    // Limpa o resultado (pasta nova)
    pub(super) fn limpar_resultado(&mut self, ui: &mut Ui) {
        if let Some(t) = ui.get_mut::<TreeView>(self.trvResultado.id()) {
            t.set_nodes(Vec::new());
        }
        self.memDetalhe.set_text(ui, "");
        self.lblResumo.set_text(ui, "");
    }

    // Grava o relatório (.xml: JUnit; o resto: HTML)
    pub(super) fn salvar_relatorio(&mut self, ui: &mut Ui, arquivo: PathBuf) {
        // Já existe: pergunta antes (o diálogo do sistema pergunta sozinho; o caminho de QA, não)
        if arquivo.exists() {
            let nome = arquivo.file_name().unwrap_or_default().to_string_lossy().to_string();
            self.perguntar_sobrescrever(ui, format!("\"{nome}\" já existe. Sobrescrever?"), arquivo);
            return;
        }
        self.gravar_relatorio(ui, arquivo);
    }

    // Grava o relatório sem perguntar
    pub(super) fn gravar_relatorio(&mut self, ui: &mut Ui, arquivo: PathBuf) {
        let Some(e) = &self.data.execucao else { return };
        let junit = arquivo.extension().is_some_and(|x| x.eq_ignore_ascii_case("xml"));
        let texto = if junit { relatorio::junit(e) } else { relatorio::html(e) };
        match std::fs::write(&arquivo, texto) {
            Ok(()) => crate::compartilhado::avisos::sucesso(ui, "Relatório salvo", &arquivo.display().to_string()),
            Err(x) => crate::compartilhado::avisos::erro(ui, "Relatório", &crate::compartilhado::arquivo::erro_gravacao(&x, &arquivo.to_string_lossy())),
        }
    }

    // A lista do histórico (a tela e o terminal gravam no mesmo lugar)
    pub(super) fn mostrar_historico(&mut self, ui: &mut Ui) {
        self.data.historico = historico::pasta_padrao().map(|p| historico::listar(&p)).unwrap_or_default();
        let linhas: Vec<String> = self.data.historico.iter().map(historico::linha).collect();
        self.lstHistorico.set_items(ui, &linhas);
    }
    // #endregion

    // #region Estado dos botões
    // Habilita o que faz sentido agora (pasta aberta, suíte aberta, rodando…)
    pub(super) fn mostrar_estado(&mut self, ui: &mut Ui) {
        let tem_pasta = self.data.pasta.is_some();
        let rodando = self.data.cancelar.is_some();
        let tem_suites = self.data.suites.iter().any(|c| c.suite.is_ok());
        let aberta_ok = self.carregada_aberta().is_some_and(|c| c.suite.is_ok());
        let caso_ok = aberta_ok
            && self.data.caso.as_ref().is_some_and(|n| {
                self.carregada_aberta().and_then(|c| c.suite.as_ref().ok()).is_some_and(|s| s.casos.iter().any(|c| &c.nome == n))
            });
        self.estVazio.set_visible(ui, !tem_pasta);
        self.tabConteudo.set_visible(ui, tem_pasta);
        self.btnNovaSuite.set_enabled(ui, tem_pasta && !rodando);
        self.btnImportar.set_enabled(ui, tem_pasta && !rodando);
        self.btnRodarTudo.set_enabled(ui, tem_suites && !rodando);
        self.btnRodarSuite.set_enabled(ui, aberta_ok && !rodando);
        self.btnRodarCaso.set_enabled(ui, caso_ok && !rodando);
        self.btnCancelar.set_enabled(ui, rodando);
        self.btnAbrirPasta.set_enabled(ui, !rodando);
        let tem_resultado = self.data.execucao.is_some();
        self.btnExportar.set_enabled(ui, tem_resultado);
        self.btnCopiarResultado.set_enabled(ui, tem_resultado);
        let tem_snapshot = self.data.execucao.as_ref().is_some_and(|e| {
            e.suites.iter().flat_map(|s| &s.casos).flat_map(|c| &c.verificacoes).any(|v| v.descricao == "snapshot" && !v.passou)
        });
        self.btnAceitarSnapshot.set_enabled(ui, tem_snapshot && !rodando && self.data.ultimo_pedido.is_some());
        let rotulo = match &self.data.caso {
            Some(n) if caso_ok => format!("Rodar \"{}\"", rotulo_curto(n, 8)),
            _ => "Rodar caso".into(),
        };
        self.btnRodarCaso.set_text(ui, rotulo);
        // O botão diz qual suíte roda (antes rodava "a aberta" sem dizer qual)
        // Com o editor sujo (um rascunho, por exemplo), o Rodar grava antes: o nome é o do editor
        let do_editor = self.data.sujo.then(|| suite::ler_texto(&self.memSuite.text(ui), "editor").ok().map(|s| s.nome)).flatten().filter(|n| !n.trim().is_empty());
        let suite = do_editor.or_else(|| self.carregada_aberta().and_then(|c| c.suite.as_ref().ok()).map(|s| s.nome.clone()));
        self.btnRodarSuite.set_hint(ui, suite.as_deref().map(|n| format!("Roda a suíte \"{n}\"")).unwrap_or_default());
        self.btnRodarSuite.set_text(ui, match suite {
            Some(n) if aberta_ok => format!("Rodar \"{}\"", rotulo_curto(&n, 8)),
            _ => "Rodar suíte".into(),
        });
        let pasta = match &self.data.pasta {
            Some(p) => format!("{} · {}", p.display(), crate::compartilhado::texto::plural(self.data.suites.len(), "suíte", "suítes")),
            None => String::new(),
        };
        self.lblPasta.set_text(ui, pasta);
    }
    // #endregion
}

// #region Auxiliares
// O nome cabendo no botão: até `maximo` letras, senão o começo e "…" (sem a contagem de caracteres)
fn rotulo_curto(nome: &str, maximo: usize) -> String {
    if nome.chars().count() <= maximo {
        return nome.to_string();
    }
    format!("{}…", nome.chars().take(maximo - 1).collect::<String>().trim_end())
}

// "12 de 14 casos passaram · 2 falharam · 1,4 s · dev"
fn resumo(e: &Execucao) -> String {
    let t = e.totais();
    let mut s = format!(
        "{} {} de {} casos passaram",
        if e.passou() { "✓" } else { "✗" },
        t.passaram,
        t.casos
    );
    if t.falharam > 0 {
        s.push_str(&format!(" · {} falharam", t.falharam));
    }
    if t.pulados > 0 {
        s.push_str(&format!(" · {} pulados", t.pulados));
    }
    s.push_str(&format!(" · {} de {} asserções · {:.1} s", t.verificacoes - t.verificacoes_falhas, t.verificacoes, e.duracao_ms as f64 / 1000.0));
    if !e.ambiente.is_empty() {
        s.push_str(&format!(" · {}", e.ambiente));
    }
    if e.cancelada {
        s.push_str(" · cancelada");
    }
    s
}
// #endregion
