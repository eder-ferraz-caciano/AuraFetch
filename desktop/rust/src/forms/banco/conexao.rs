//! A aba Conexão: os campos, as conexões salvas (sem senha; a senha fica no chaveiro) e a
//! leitura do schema em segundo plano, só leitura.

#[allow(unused_imports)]
use super::*;

use aylis::prelude::handles::Handle;

use crate::compartilhado::estados::{self, Estado};
use crate::modulos::banco::catalogo;
use crate::modulos::banco::conexao::{self as conexao_banco, Conexao, TipoBanco};

/// Depois de quantos segundos sem resposta a leitura é abandonada (o statement_timeout do
/// servidor é 60 s, mas um servidor que parou de responder não manda nem o erro).
pub(super) const LIMITE_LEITURA: u32 = 75;

/// A chave da lista de conexões salvas nas preferências.
const CHAVE_CONEXOES: &str = "conexoes";

impl FrmBanco {
    // #region Campos
    // O tipo escolhido no seletor
    fn tipo(&self, ui: &Ui) -> TipoBanco {
        usize::try_from(self.cmbTipo.item_index(ui)).ok().and_then(|i| TipoBanco::TODOS.get(i).copied()).unwrap_or_default()
    }

    // A conexão dos campos (sem a senha)
    pub(super) fn conexao_da_tela(&self, ui: &Ui) -> Conexao {
        Conexao {
            tipo: self.tipo(ui),
            host: self.edtHost.text(ui).trim().to_string(),
            porta: conexao_banco::ler_porta(&self.edtPorta.text(ui)).unwrap_or(0),
            banco: self.edtBanco.text(ui).trim().to_string(),
            usuario: self.edtUsuario.text(ui).trim().to_string(),
            lembrar_senha: self.chkLembrar.checked(ui),
        }
        .normalizada()
    }

    // Troca de tipo: a porta padrão no campo, os campos que o SQLite não usa e o campo Banco
    // de cada um (o caminho do arquivo não vai parar no nome do banco do servidor, e vice-versa)
    pub(super) fn tipo_mudou(&mut self, ui: &mut Ui) {
        let tipo = self.tipo(ui);
        let anterior = self.data.tipo_anterior.replace(tipo);
        let sqlite = tipo == TipoBanco::Sqlite;
        if let Some(antes) = anterior.filter(|a| *a != tipo) {
            let era_sqlite = antes == TipoBanco::Sqlite;
            if era_sqlite != sqlite {
                let guardado = std::mem::take(&mut self.data.banco_do_outro);
                self.data.banco_do_outro = self.edtBanco.text(ui);
                self.edtBanco.set_text(ui, guardado);
            }
            // A porta que era a padrão do tipo anterior vira a padrão do novo
            let porta = self.edtPorta.text(ui);
            if porta.trim().is_empty() || porta.trim() == antes.porta_padrao().to_string() {
                self.edtPorta.set_text(ui, if sqlite { String::new() } else { tipo.porta_padrao().to_string() });
            }
        } else if !sqlite && self.edtPorta.text(ui).trim().is_empty() {
            self.edtPorta.set_text(ui, tipo.porta_padrao().to_string());
        }
        self.edtPorta.set_placeholder(ui, format!("{} (padrão)", tipo.porta_padrao()));
        for id in [self.pnlServidor.id(), self.lblServidor.id(), self.lblUsuario.id(), self.edtUsuario.id(), self.edtSenha.id(), self.chkLembrar.id()] {
            let _ = ui.set_prop(id, "visible", !sqlite);
        }
        self.btnEscolherSqlite.set_visible(ui, sqlite);
        self.lblBanco.set_text(ui, if sqlite { "Arquivo do banco" } else { "Nome do banco" });
        self.edtBanco.set_placeholder(ui, if sqlite { "/caminho/banco.sqlite" } else { "nome_do_banco" });
    }
    // #endregion

    // #region Leitura do schema
    // Conecta (só leitura) e lê o catálogo em segundo plano
    pub(super) fn ler_schema(&mut self, ui: &mut Ui) {
        let conexao = self.conexao_da_tela(ui);
        if conexao.tipo != TipoBanco::Sqlite {
            if let Err(erro) = conexao_banco::ler_porta(&self.edtPorta.text(ui)) {
                self.edtPorta.set_error(ui, conexao_banco::PORTA_CURTA);
                self.lblConexao.set_text(ui, format!("⚠ {erro}"));
                self.edtPorta.set_focus(ui);
                return;
            }
        }
        if let Err(erro) = conexao.validar() {
            self.lblConexao.set_text(ui, format!("⚠ {erro}"));
            return;
        }
        let digitada = self.edtSenha.text(ui);
        let senha = if digitada.is_empty() && conexao.tipo != TipoBanco::Sqlite {
            match conexao_banco::ler_senha(&conexao) {
                Ok(Some(guardada)) => guardada,
                // Sem senha digitada nem guardada: pedir, em vez de deixar o banco recusar
                _ => {
                    self.lblConexao.set_text(ui, "⚠ Digite a senha (ela não está guardada no chaveiro; marque \"Lembrar\" para guardar).");
                    self.edtSenha.set_focus(ui);
                    return;
                }
            }
        } else {
            digitada.clone()
        };
        self.data.geracao += 1;
        self.data.validador = None;
        let geracao = self.data.geracao;
        self.btnLer.set_enabled(ui, false);
        self.data.segundos_lendo = 0;
        self.btnCancelarLeitura.set_visible(ui, true);
        self.tmrLeitura.set_enabled(ui, true);
        self.lblConexao.set_text(ui, format!("Lendo o catálogo de {}…", conexao.rotulo()));
        if self.data.canvas.is_some() && self.diagrama(ui).is_none_or(|d| d.tabelas.is_empty()) {
            estados::mostrar(ui, self.estVazio.id(), self.pnlDesenho.id(), Estado::Carregando("Lendo o schema (só leitura)…"));
        }
        let dono = self.form.id();
        // Servidor local: pelo repasse, que o Cancelar fecha (o driver não deixa fechar o socket)
        let (rele, para_ler) = match conexao.pelo_rele() {
            Some((rele, por)) => (Some(rele), por),
            None => (None, conexao.clone()),
        };
        // A sessão do servidor fica anotada: se a leitura for abandonada, ela é encerrada lá
        let sessao = std::sync::Arc::new(std::sync::Mutex::new(None));
        self.data.leitura = Some((conexao.clone(), senha.clone(), sessao.clone(), rele));
        // O status antigo ("Salvo em…") sai: agora a tela está lendo
        self.lblStatus.set_text(ui, format!("⏳ Lendo o schema de {}…", conexao.rotulo()));
        let digitado = conexao.clone();
        ui.background(
            dono,
            move || {
                let db = para_ler.conectar(&senha).map_err(|e| digitado.sem_rele(&e, &para_ler))?;
                if let Ok(mut s) = sessao.lock() {
                    *s = conexao_banco::id_da_sessao(&db, para_ler.tipo);
                }
                let lido = catalogo::ler(&db, para_ler.tipo, &para_ler.banco).map_err(|e| digitado.sem_rele(&e, &para_ler))?;
                // Do Postgres, a sessão fica aberta para o editor conferir no servidor
                let validador = (para_ler.tipo == TipoBanco::Postgres).then_some(db);
                Ok::<_, String>((lido, senha, validador))
            },
            move |ui, resultado| {
                ui.with_form::<FrmBanco>(dono, move |form, ui| {
                    if form.data.geracao != geracao {
                        return;
                    }
                    let rele = form.data.leitura.as_mut().and_then(|l| l.3.take());
                    form.fim_da_leitura(ui);
                    match resultado {
                        Ok((diagrama, senha, validador)) => {
                            form.schema_lido(ui, conexao, diagrama, &senha, !digitada.is_empty());
                            form.data.validador = validador.map(|db| (db, rele));
                        }
                        Err(erro) => {
                            form.lblConexao.set_text(ui, format!("⚠ {erro}"));
                            form.lblStatus.set_text(ui, format!("⚠ A leitura não deu certo: {erro}"));
                            if form.diagrama(ui).is_none_or(|d| d.tabelas.is_empty()) {
                                estados::mostrar(ui, form.estVazio.id(), form.pnlDesenho.id(), Estado::Erro(&erro));
                            }
                        }
                    }
                });
            },
        );
    }

    // A leitura acabou (ou foi abandonada): Ler de volta, sem Cancelar nem relógio
    fn fim_da_leitura(&mut self, ui: &mut Ui) {
        self.data.leitura = None;
        self.btnLer.set_enabled(ui, true);
        self.btnCancelarLeitura.set_visible(ui, false);
        self.tmrLeitura.set_enabled(ui, false);
    }

    // Abandona a leitura em andamento: o resultado dela, se chegar, é descartado; o diagrama
    // que estava na tela continua
    pub(super) fn cancelar_leitura(&mut self, ui: &mut Ui, aviso: &str) {
        self.data.geracao += 1;
        // Encerra a sessão no servidor (em segundo plano: o servidor pode estar mudo)
        if let Some((conexao, senha, sessao, rele)) = self.data.leitura.take() {
            // O socket local fecha já; a sessão no servidor é encerrada em segundo plano
            if let Some(rele) = rele {
                rele.fechar();
            }
            std::thread::spawn(move || {
                if let Some(id) = sessao.lock().ok().and_then(|s| *s) {
                    let _ = conexao_banco::encerrar_sessao(&conexao, &senha, id);
                }
            });
        }
        self.fim_da_leitura(ui);
        self.lblConexao.set_text(ui, format!("⚠ {aviso}"));
        self.lblStatus.set_text(ui, format!("⚠ {aviso}"));
        if self.diagrama(ui).is_none_or(|d| d.tabelas.is_empty()) {
            estados::mostrar(ui, self.estVazio.id(), self.pnlDesenho.id(), Estado::Erro(aviso));
        }
    }

    // Um segundo a mais de leitura: passou do limite, o servidor parou de responder
    pub(super) fn conferir_leitura(&mut self, ui: &mut Ui) {
        self.data.segundos_lendo += 1;
        let s = self.data.segundos_lendo;
        if s >= LIMITE_LEITURA {
            self.cancelar_leitura(ui, &format!("O servidor parou de responder (mais de {LIMITE_LEITURA} s sem terminar a leitura). Confira a rede e leia de novo."));
        } else if s >= 5 {
            self.lblConexao.set_text(ui, format!("Lendo o catálogo… {s} s (Cancelar interrompe)."));
        }
    }

    // O schema chegou: guarda a conexão (e a senha no chaveiro, se pedido) e mostra
    fn schema_lido(&mut self, ui: &mut Ui, conexao: Conexao, diagrama: crate::modulos::banco::modelo::Diagrama, senha: &str, digitada: bool) {
        let mut aviso = format!("✓ {} tabela(s) lidas de {} (só leitura).", diagrama.tabelas.len(), conexao.rotulo());
        if conexao.tipo != TipoBanco::Sqlite && digitada {
            let resultado = if conexao.lembrar_senha {
                conexao_banco::guardar_senha(&conexao, senha).map(|_| " Senha guardada no chaveiro do sistema.")
            } else {
                conexao_banco::esquecer_senha(&conexao).map(|_| "")
            };
            match resultado {
                Ok(texto) => aviso.push_str(texto),
                Err(erro) => aviso.push_str(&format!(" ⚠ {erro}")),
            }
        }
        // O inventário já avisa aqui (sem esperar o DDL): a contagem e os primeiros
        let n = diagrama.avisos.len();
        if n > 0 {
            let primeiros: Vec<String> = diagrama.avisos.iter().take(2).map(|a| a.chars().take(90).collect()).collect();
            aviso.push_str(&format!(
                " ⚠ {n} aviso(s) do que o diagrama não guarda: {}{} (a lista completa sai no topo do DDL).",
                primeiros.join("; "),
                if n > 2 { format!("; e mais {}", n - 2) } else { String::new() }
            ));
        }
        self.edtSenha.set_text(ui, "");
        self.lblConexao.set_text(ui, aviso);
        self.lembrar_conexao(ui, &conexao);
        let projeto = format!("db:{}", conexao.chave());
        let origem = conexao.tipo.rotulo().to_string();
        let n = diagrama.avisos.len();
        self.carregar(ui, diagrama, projeto, &origem);
        if n > 0 {
            self.lblStatus.set_text(ui, format!("⚠ Lido com {n} aviso(s) do que o diagrama não guarda (detalhes na conexão e no topo do DDL)."));
        }
        self.tabLateral.set_tab_index(ui, 1);
    }
    // #endregion

    // #region Conexões salvas
    // Lê a lista salva e preenche o seletor
    pub(super) fn carregar_conexoes(&mut self, ui: &mut Ui) {
        let texto = self.stoBanco.read(ui, CHAVE_CONEXOES, "[]").unwrap_or_default();
        // Normaliza e tira repetidas (as salvas antes de o SQLite ignorar host e porta)
        let lidas: Vec<Conexao> = serde_json::from_str(&texto).unwrap_or_default();
        self.data.conexoes.clear();
        for c in lidas.into_iter().map(Conexao::normalizada) {
            if !self.data.conexoes.iter().any(|j| j.chave() == c.chave()) {
                self.data.conexoes.push(c);
            }
        }
        self.mostrar_conexoes(ui);
    }

    // Os rótulos no seletor
    fn mostrar_conexoes(&mut self, ui: &mut Ui) {
        let rotulos: Vec<String> = self.data.conexoes.iter().map(|c| crate::compartilhado::texto::item_de_lista(&c.rotulo())).collect();
        self.cmbSalvas.set_items(ui, &rotulos);
        self.cmbSalvas.set_placeholder(ui, if rotulos.is_empty() { "Nenhuma ainda" } else { "Escolha uma conexão" });
        self.btnEsquecer.set_enabled(ui, !rotulos.is_empty());
    }

    // Põe a conexão no topo da lista salva (sem senha)
    fn lembrar_conexao(&mut self, ui: &mut Ui, conexao: &Conexao) {
        self.data.conexoes.retain(|c| c.chave() != conexao.chave());
        self.data.conexoes.insert(0, conexao.clone());
        self.data.conexoes.truncate(20);
        if let Ok(texto) = serde_json::to_string(&self.data.conexoes) {
            let _ = self.stoBanco.write(ui, CHAVE_CONEXOES, &texto);
        }
        self.mostrar_conexoes(ui);
        self.data.ignorar_salva = Some(0);
        self.cmbSalvas.set_item_index(ui, 0);
    }

    // Preenche os campos com a conexão salva escolhida
    pub(super) fn usar_salva(&mut self, ui: &mut Ui) {
        let Some(c) = usize::try_from(self.cmbSalvas.item_index(ui)).ok().and_then(|i| self.data.conexoes.get(i)).cloned() else {
            return;
        };
        let indice = TipoBanco::TODOS.iter().position(|t| *t == c.tipo).unwrap_or(0);
        self.cmbTipo.set_item_index(ui, indice as i64);
        self.data.tipo_anterior = Some(c.tipo);
        self.tipo_mudou(ui);
        self.edtHost.set_text(ui, c.host.clone());
        self.edtPorta.set_text(ui, if c.tipo == TipoBanco::Sqlite { String::new() } else { c.porta_efetiva().to_string() });
        self.edtBanco.set_text(ui, c.banco.clone());
        self.edtUsuario.set_text(ui, c.usuario.clone());
        self.chkLembrar.set_checked(ui, c.lembrar_senha);
        self.edtSenha.set_text(ui, "");
        let aviso = match (c.tipo, conexao_banco::ler_senha(&c)) {
            (TipoBanco::Sqlite, _) => "Arquivo SQLite: clique em Ler o schema.".to_string(),
            (_, Ok(Some(_))) => "🔑 A senha está no chaveiro do sistema: clique em Ler o schema.".to_string(),
            (_, Ok(None)) => "Digite a senha (esta conexão foi salva sem ela).".to_string(),
            (_, Err(erro)) => format!("Digite a senha (não li o chaveiro: {erro})."),
        };
        self.lblConexao.set_text(ui, aviso);
    }

    // Esquece a conexão escolhida, a senha e o layout dela
    pub(super) fn esquecer_salva(&mut self, ui: &mut Ui, indice: usize) {
        if indice >= self.data.conexoes.len() {
            return;
        }
        let c = self.data.conexoes.remove(indice);
        let senha = if c.tipo == TipoBanco::Sqlite { Ok(false) } else { conexao_banco::esquecer_senha(&c) };
        let _ = self.stoBanco.remove(ui, &crate::modulos::banco::visao::chave(&format!("db:{}", c.chave())));
        if let Ok(texto) = serde_json::to_string(&self.data.conexoes) {
            let _ = self.stoBanco.write(ui, CHAVE_CONEXOES, &texto);
        }
        self.mostrar_conexoes(ui);
        self.lblConexao.set_text(
            ui,
            match senha {
                Ok(true) => format!("Esquecida: {} (e a senha guardada no chaveiro).", c.rotulo()),
                Ok(false) => format!("Esquecida: {}.", c.rotulo()),
                Err(erro) => format!("Esquecida: {}. ⚠ {erro}", c.rotulo()),
            },
        );
    }
    // #endregion
}
