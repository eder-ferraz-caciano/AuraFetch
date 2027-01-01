//! Importar e exportar, Código: os auxiliares da tela do HTTP.

#[allow(unused_imports)]
use super::*;

impl FrmHttp {
    // Modo QA (AURAFETCH_QA_TOKEN): o campo de caminho troca os diálogos nativos, que o MCP
    // não alcança; fora do modo QA o campo nem aparece
    // None: abre o diálogo; Some(None): caminho recusado (já avisado); Some(Some(c)): usa c
    pub(super) fn caminho_qa(&mut self, ui: &mut Ui) -> Option<Option<String>> {
        if !modo_qa() {
            return None;
        }
        let caminho = self.edtQaCaminho.text(ui).trim().to_string();
        if caminho.is_empty() {
            // Vazio: o diálogo abre, e o aviso antigo ("✔ … salvo em") não fica parecendo o novo
            self.aviso_colecao(
                ui,
                "Campo de QA vazio: escolha o arquivo na janela que abriu.",
            );
            return None;
        }
        if !std::path::Path::new(&caminho).is_absolute() {
            self.aviso_colecao(
                ui,
                "✖ O caminho de QA precisa ser absoluto (começar com /): relativo gravaria na pasta de trabalho do app.",
            );
            return Some(None);
        }
        Some(Some(caminho))
    }

    // Grava o export só para o dono (0600: pode ter tokens e senhas)
    pub(super) fn gravar_exportacao(&mut self, ui: &mut Ui, destino: &str) {
        self.exportar_em(ui, destino, false);
    }

    // Grava o export; sem `com_segredos`, as senhas e tokens ficam de fora e a barra oferece
    // exportar de novo com eles
    pub(super) fn exportar_em(&mut self, ui: &mut Ui, destino: &str, com_segredos: bool) {
        let destino = destino.to_string();
        let workspace = self
            .workspace_atual()
            .map(|w| (w.id.clone(), w.name.clone(), contar(w)));
        let id = workspace.as_ref().map(|w| w.0.clone());
        let segredos = crate::modulos::http::segredos::contar(&self.data.banco);
        let resultado = intercambio::exportar(&self.data.banco, id.as_deref(), com_segredos)
            .and_then(|texto| {
            crate::compartilhado::arquivo::gravar_privado(&destino, texto.as_bytes())
        });
        match resultado {
            Ok(()) => {
                // Diz o que foi: o workspace e quantas requisições, ou a coleção toda
                let oque = match &workspace {
                    Some((_, nome, n)) => format!(
                        "workspace \"{}\" ({})",
                        crate::compartilhado::texto::valor(nome),
                        crate::compartilhado::texto::plural(*n, "requisição", "requisições")
                    ),
                    None => "a coleção inteira".to_string(),
                };
                let quantos =
                    crate::compartilhado::texto::plural(segredos, "senha/token", "senhas/tokens");
                let fora = match segredos {
                    0 => String::new(),
                    _ if com_segredos => format!(" (com {quantos})"),
                    _ => format!(" ({quantos} de fora)"),
                };
                self.aviso_colecao(ui, &format!("✔ Exportado {oque}{fora} em {destino}"));
                crate::compartilhado::avisos::sucesso(ui, &format!("Exportado {oque}"), &destino);
                if com_segredos {
                    // N4: a barra some e a confirmação diz que saiu com os segredos
                    self.fechar_confirmacao(ui);
                } else if segredos > 0 {
                    self.confirmar(
                        ui,
                        Acao::ExportarComSegredos(destino.clone()),
                        "O export saiu sem senhas e tokens. Exportar de novo com eles?",
                        "Incluir segredos",
                    );
                }
            }
            Err(erro) => {
                self.aviso_colecao(ui, &format!("✖ Não exportou: {erro}"));
                crate::compartilhado::avisos::erro(ui, "Não exportou", &erro);
            }
        }
    }

    // Gera o snippet da requisição aberta na linguagem escolhida
    pub(super) fn atualizar_codigo(&mut self, ui: &mut Ui) {
        // Só quando a aba Código está à vista (Corpo, Headers, Console, Código)
        if self.tabResposta.tab_index(ui) != 3 {
            return;
        }
        let (Some(id), Some(r)) = (self.data.atual.clone(), self.requisicao_atual().cloned())
        else {
            self.memCodigoGerado.set_text(ui, "");
            return;
        };
        let (texto, sintaxe) = match montagem::montar(&self.data.banco, &id, &r) {
            Ok(p) => {
                let fonte = intercambio::fonte(&r, &montagem::escopo(&self.data.banco, &id));
                intercambio::codigo(self.cmbCodigo.item_index(ui), &p, &fonte)
            }
            Err(erro) => (format!("# {erro}"), "shell"),
        };
        // Na tela, os segredos vão mascarados (como no resto do app)
        let segredos = montagem::segredos_do_envio(&self.data.banco, &id, &r);
        let mut texto = montagem::mascarar(&texto, &segredos);
        // O Basic é usuário:senha em base64 (decodifica sem esforço): também mascarado
        for (k, valor) in montagem::montar(&self.data.banco, &id, &r).map(|p| p.headers).unwrap_or_default() {
            if k.eq_ignore_ascii_case("authorization")
                && let Some(b64) = valor.strip_prefix("Basic ").map(str::trim).filter(|b| b.len() > 4)
            {
                texto = texto.replace(b64, "••••••");
            }
        }
        crate::compartilhado::realce::sintaxe_segura(
            ui,
            self.memCodigoGerado.id(),
            sintaxe,
            &texto,
        );
        self.memCodigoGerado.set_text(ui, texto);
    }

    // #region Corpos dos eventos
    // Cria a requisição do cURL colado (na pasta aberta)
    pub(super) fn criar_do_curl(&mut self, ui: &mut Ui) {
        let texto = self.memCurl.text(ui);
        match intercambio::de_curl(&texto) {
            Ok(r) => {
                let mut no = modelo::nova_requisicao(&r.name);
                let id = no.id.clone();
                no.request = Some(Requisicao { id, ..r });
                self.pnlCurl.set_visible(ui, false);
                self.frmHttp_resize(ui, self.form);
                self.log(ui, &format!("Requisição criada do cURL: {}", no.name));
                self.incluir(ui, no);
            }
            Err(erro) => {
                self.lblCurl.set_text(ui, format!("✖ {erro}"));
            }
        }
    }

    // Importa um arquivo de coleção; diz no console e num aviso o que entrou
    pub fn importar_arquivo(&mut self, ui: &mut Ui, caminho: &str) {
        use crate::compartilhado::arquivo;
        let nome = arquivo::nome_para_mensagem("", caminho);
        let lido = arquivo::conferir_arquivo(caminho)
            .map_err(|e| format!("{nome}: {e}."))
            .and_then(|m| {
                if m.len() > 50 * 1024 * 1024 {
                    Err(format!("{nome} passa de 50 MB."))
                } else {
                    std::fs::read_to_string(caminho)
                        .map_err(|e| format!("{nome}: {}.", arquivo::erro(&e)))
                }
            })
            .and_then(|texto| intercambio::importar(&texto));
        match lido {
            Ok(importado) => {
                let origem = importado.origem;
                let primeiro = importado
                    .workspaces
                    .first()
                    .map(|w| w.name.clone())
                    .unwrap_or_default();
                let avisos = importado.avisos.clone();
                let quantos = intercambio::juntar(&mut self.data.banco, importado);
                let novo = self.data.banco.collection.last().map(|w| w.id.clone());
                let texto = format!(
                    "{} de {origem} ({primeiro}{}).",
                    crate::compartilhado::texto::plural(
                        quantos,
                        "workspace importado",
                        "workspaces importados"
                    ),
                    if quantos > 1 { "…" } else { "" }
                );
                for aviso in &avisos {
                    self.log(ui, &format!("⚠ {aviso}"));
                }
                let resumo = if avisos.is_empty() {
                    format!("✔ {texto}")
                } else {
                    format!(
                        "⚠ {texto} {} (veja o Console).",
                        crate::compartilhado::texto::plural(
                            avisos.len(),
                            "item ficou de fora ou mudou",
                            "itens ficaram de fora ou mudaram"
                        )
                    )
                };
                self.depois_de_mudar(ui, novo);
                self.aviso_colecao(ui, &resumo);
                crate::compartilhado::avisos::sucesso(ui, "Coleção importada", &resumo);
            }
            Err(erro) => {
                self.aviso_colecao(ui, &format!("✖ Não importou: {erro}"));
                crate::compartilhado::avisos::erro(ui, "Não importou", &erro);
            }
        }
    }

    // Escolhe onde exportar (o workspace do nó aberto, ou tudo)
    pub(super) fn escolher_exportacao(&mut self, ui: &mut Ui) {
        match self.caminho_qa(ui) {
            Some(Some(caminho)) => {
                return self.dlgExportar_select(ui, self.dlgExportar, vec![caminho]);
            }
            Some(None) => return,
            None => {}
        }
        let nome = self
            .workspace_atual()
            .map_or("aurafetch_workspace".to_string(), |w| {
                let base: String = w
                    .name
                    .chars()
                    .map(|c| if c.is_alphanumeric() { c } else { '_' })
                    .collect();
                format!("aurafetch_{base}")
            });
        let _ = ui.set_prop(self.dlgExportar.id(), "file_name", format!("{nome}.json"));
        self.dlgExportar.execute(ui);
    }

    // Grava o JSON exportado (mesmo formato do React)
    pub(super) fn exportar_para(&mut self, ui: &mut Ui, value: Vec<String>) {
        let Some(destino) = value.into_iter().next() else {
            return;
        };
        // Já existe: pergunta antes de substituir (na própria tela); o aviso antigo sai
        if std::path::Path::new(&destino).is_file() {
            self.aviso_colecao(ui, "");
            let pergunta = format!(
                "Já existe {}. Substituir pelo export?",
                crate::compartilhado::arquivo::nome_para_mensagem("", &destino)
            );
            return self.confirmar(
                ui,
                Acao::SobrescreverExportacao(destino),
                &pergunta,
                "Substituir",
            );
        }
        self.gravar_exportacao(ui, &destino);
    }
    // #endregion

    // #region Virar teste
    // O caso (em YAML, como item da lista casos:) da requisição aberta e da última resposta
    pub(super) fn caso_da_resposta(&self) -> Option<(String, Vec<String>)> {
        let r = self.data.resposta.as_ref()?;
        let requisicao = self.requisicao_atual()?;
        let base = crate::modulos::testes_api::importacao::de_requisicao(requisicao);
        let mut caso = crate::modulos::testes_api::importacao::de_resposta(
            base.pedido,
            &base.nome,
            r.status,
            r.tempo_ms,
            &r.corpo,
        );
        let trocados = crate::modulos::testes_api::importacao::proteger_segredos(&mut caso);
        let yaml = crate::modulos::testes_api::importacao::suite_com_caso(&caso).ok()?;
        Some((yaml, trocados))
    }
    // #endregion
}
