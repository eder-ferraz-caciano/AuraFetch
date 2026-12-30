//! Editor, Auth da requisição, Corpo, GraphQL: os auxiliares da tela do HTTP.

#[allow(unused_imports)]
use super::*;

impl FrmHttp {
    // Mostra o nó no editor do tipo dele (requisição, pasta, workspace) ou o estado vazio
    pub(super) fn abrir(&mut self, ui: &mut Ui, id: Option<String>) {
        // Trocar de item não cancela o envio nem fecha o WebSocket: os dois ficam presos à
        // requisição deles, e a resposta (ou a conversa) volta quando ela é reaberta
        self.data.atual = id.clone();
        self.fechar_confirmacao(ui);
        // Aviso da coleção é do que acabou de acontecer: não fica para o próximo item
        self.aviso_colecao(ui, "");
        self.edtQaCaminho.set_visible(ui, modo_qa());
        self.mostrar_sem_resposta(ui);
        let no = id
            .as_deref()
            .and_then(|i| modelo::achar(&self.data.banco.collection, i))
            .cloned();
        self.redesenhar_arvore(ui);
        self.mostrar_ambientes_do_workspace(ui);
        let Some(no) = no else {
            self.painel(ui, "");
            return;
        };
        self.edtNome.set_text(ui, no.name.clone());
        self.painel(ui, &no.tipo);
        match no.tipo.as_str() {
            "folder" => self.abrir_pasta(ui, &no),
            "workspace" => self.abrir_workspace(ui, &no),
            _ => {
                if let Some(r) = no.request.as_ref() {
                    self.abrir_requisicao(ui, r);
                    // Depois do editor: preencher o método não pode apagar a resposta guardada
                    if r.method != "WS" {
                        self.restaurar_resposta(ui);
                    }
                    // O último download desta requisição vence o status do envio antigo
                    if let Some((_, texto)) = self.data.ultimo_download.as_ref().filter(|(d, _)| d == &no.id) {
                        self.lblStatus.set_text(ui, texto.clone());
                    }
                }
            }
        }
    }

    // Preenche o editor da requisição
    pub(super) fn abrir_requisicao(&mut self, ui: &mut Ui, r: &Requisicao) {
        // Método fora da lista (arquivo editado à mão): avisa, o envio recusa com mensagem
        if !METODOS.contains(&r.method.to_uppercase().as_str()) {
            self.aviso(
                ui,
                &format!(
                    "⚠ Método {} não suportado: escolha um no combo.",
                    crate::compartilhado::texto::valor(&r.method)
                ),
            );
        }
        let metodo = METODOS
            .iter()
            .position(|m| *m == r.method.to_uppercase())
            .unwrap_or(0);
        self.cmbMetodo.set_item_index(ui, metodo as i64);
        self.mostrar_ambiente_req(ui);
        self.atualizar_dica_url(ui);
        self.mostrar_scripts(
            ui,
            false,
            r.pre_request_script.as_deref().unwrap_or(""),
            r.post_response_script.as_deref().unwrap_or(""),
        );
        // Dado antigo ou importado com a query só nas linhas: a URL passa a mostrá-la (espelho)
        let na_url = pares::query_da_url(&r.url);
        let falta = r.query_params.iter().any(|q| {
            q.enabled && !q.key.trim().is_empty() && !na_url.iter().any(|(_, k, v)| *k == q.key && *v == q.value)
        });
        let url = if falta { pares::url_pela_query(&r.url, &r.query_params) } else { r.url.clone() };
        if url != r.url {
            let nova = url.clone();
            self.alterar(|x| troca(&mut x.url, nova));
        }
        self.edtUrl.set_text(ui, url);
        self.memParams
            .set_text(ui, pares::escrever_params(&r.query_params, &r.params));
        self.memHeaders
            .set_text(ui, pares::escrever(&r.headers, ": "));
        let auth = AUTH.iter().position(|a| *a == r.auth.tipo).unwrap_or(0);
        self.cmbAuth.set_item_index(ui, auth as i64);
        self.mostrar_auth(ui, r);
        let corpo = CORPOS.iter().position(|c| *c == r.body_type).unwrap_or(1);
        self.cmbCorpo.set_item_index(ui, corpo as i64);
        self.mostrar_corpo(ui, r);
        self.mostrar_opcoes(ui, &r.options);
        self.mostrar_testes(ui, r);
        self.mostrar_botao_baixar(ui);
        self.aviso(ui, "");
        self.modo_ws(ui, r.method == "WS");
    }

    // Os campos da auth da requisição, com o que a pasta passa quando é herdada
    pub(super) fn mostrar_auth(&self, ui: &mut Ui, r: &Requisicao) {
        let dica = match r.auth.tipo.as_str() {
            "inherit" => {
                let id = self.data.atual.clone().unwrap_or_default();
                let herdada = montagem::auth_herdada(&self.data.banco, &id);
                match herdada.tipo.as_str() {
                    "none" => {
                        "Herdando da pasta: nenhuma pasta acima define autenticação.".to_string()
                    }
                    tipo => format!("Herdando da pasta: {}.", nome_auth(tipo)),
                }
            }
            "none" => "Sem autenticação.".to_string(),
            _ => "Use {{variavel}} para não deixar o segredo na requisição.".to_string(),
        };
        mostrar_auth_em(ui, self.controles_requisicao(), &r.auth, &dica);
        self.mostrar_oauth(ui, r);
    }

    // O editor do corpo de cada tipo (JSON, formulário em linhas, arquivo, nada)
    pub(super) fn mostrar_corpo(&self, ui: &mut Ui, r: &Requisicao) {
        let binario = r.body_type == "binary";
        let graphql = r.body_type == "graphql";
        self.pnlGraphqlVars.set_visible(ui, graphql);
        if graphql {
            self.memGraphqlVariaveis
                .set_text(ui, r.graphql_variables.clone().unwrap_or_default());
        }
        // No form-data o botão acrescenta uma linha "arquivo = @caminho" por arquivo escolhido
        self.edtArquivo.set_visible(ui, binario);
        self.btnArquivo
            .set_visible(ui, binario || r.body_type == "form-data");
        self.edtArquivo.set_text(
            ui,
            r.binary_file
                .as_ref()
                .map(|a| a.path.clone())
                .unwrap_or_default(),
        );
        let (texto, sintaxe, dica, editavel) = match r.body_type.as_str() {
            "json" => (
                r.body.clone(),
                "json",
                "Corpo JSON (aceita {{variaveis}})",
                true,
            ),
            "urlencoded" => (
                pares::escrever_form(&r.form_data),
                "",
                "Uma linha por campo: chave = valor. # desliga a linha.",
                true,
            ),
            "form-data" => (
                pares::escrever_form(&r.form_data),
                "",
                "Uma linha por campo: chave = valor, ou arquivo = @/caminho/do/arquivo (o botão Escolher… acrescenta). Repita a chave para vários arquivos. # desliga a linha.",
                true,
            ),
            "text" => (
                r.body.clone(),
                "",
                "Corpo em texto puro (text/plain; aceita {{variaveis}})",
                true,
            ),
            "xml" => (
                r.body.clone(),
                "xml",
                "Corpo XML (application/xml; aceita {{variaveis}})",
                true,
            ),
            "graphql" => (
                r.graphql_query.clone().unwrap_or_default(),
                "graphql",
                "query { usuario(id: $id) { nome } } (vai como JSON {query, variables})",
                true,
            ),
            "binary" => (
                String::new(),
                "",
                "O corpo é o arquivo escolhido acima (até 50 MB).",
                false,
            ),
            _ => (String::new(), "", "Sem corpo.", false),
        };
        crate::compartilhado::realce::sintaxe_segura(ui, self.memCorpo.id(), sintaxe, &texto);
        let _ = ui.set_prop(self.memCorpo.id(), "placeholder", dica);
        let _ = ui.set_prop(self.memCorpo.id(), "read_only", !editavel);
        self.memCorpo.set_text(ui, texto);
    }

    // Form-data: cada arquivo escolhido vira um campo "arquivo" (ou "arquivo2"…) no fim
    pub(super) fn anexar_arquivos(&mut self, ui: &mut Ui, caminhos: Vec<String>) {
        if caminhos.is_empty() {
            return;
        }
        let mut texto = self.memCorpo.text(ui);
        for caminho in &caminhos {
            if !texto.is_empty() && !texto.ends_with('\n') {
                texto.push('\n');
            }
            texto.push_str(&format!("arquivo = @{caminho}"));
        }
        self.memCorpo.set_text(ui, texto.clone());
        let campos = {
            let atuais = self
                .requisicao_atual()
                .map(|r| r.form_data.clone())
                .unwrap_or_default();
            pares::ler_form(&texto, &atuais)
        };
        if self.alterar(|r| troca(&mut r.form_data, campos)) {
            self.agendar_gravacao(ui);
        }
        self.log(
            ui,
            &format!("Anexado ao form-data: {} arquivo(s).", caminhos.len()),
        );
    }
}
