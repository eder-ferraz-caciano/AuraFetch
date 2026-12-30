//! O formulário de variáveis (globais, ambiente e pasta): uma grade com chave, valor,
//! descrição e secreta; o editor de texto fica como alternativa ("Editar como texto").

#[allow(unused_imports)]
use super::*;

/// O que a grade mostra no lugar do valor de uma variável secreta.
const MASCARA: &str = "••••••";

/// Qual das três grades.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Nivel {
    Globais,
    Ambiente,
    Pasta,
}

impl FrmHttp {
    // #region Componentes
    // O dataset, a grade, o editor de texto e a caixa do nível
    fn partes_grade(
        &self,
        nivel: Nivel,
    ) -> (
        ComponentId,
        crate::generated::DataGrid,
        crate::generated::CodeEditor,
        crate::generated::CheckBox,
    ) {
        match nivel {
            Nivel::Globais => (self.cdsVarGlobais.id(), self.grdVarGlobais, self.memGlobais, self.chkVarTextoGlobais),
            Nivel::Ambiente => (self.cdsVarAmbiente.id(), self.grdVarAmbiente, self.memVariaveisAmbiente, self.chkVarTextoAmbiente),
            Nivel::Pasta => (self.cdsVarPasta.id(), self.grdVarPasta, self.memVariaveisPasta, self.chkVarTextoPasta),
        }
    }

    // As variáveis do nível como estão na coleção
    fn variaveis_do_nivel(&self, ui: &Ui, nivel: Nivel) -> Vec<Variavel> {
        match nivel {
            Nivel::Globais => self.data.banco.globals.clone(),
            Nivel::Ambiente => {
                let id = self.data.ambiente_editado.clone();
                self.ambientes()
                    .into_iter()
                    .find(|a| Some(&a.id) == id.as_ref())
                    .map(|a| a.variables)
                    .unwrap_or_default()
            }
            Nivel::Pasta => self.variaveis_pasta_mostradas(ui),
        }
    }
    // #endregion

    // #region Grade ← coleção
    // Enche a grade com as variáveis (as secretas mascaradas)
    pub(super) fn encher_grade(&mut self, ui: &mut Ui, nivel: Nivel) {
        if self.data.sincronizando_grade {
            return;
        }
        let (cds, ..) = self.partes_grade(nivel);
        let linhas: Vec<serde_json::Value> = self
            .variaveis_do_nivel(ui, nivel)
            .iter()
            .map(|v| {
                serde_json::json!({
                    "id": v.id,
                    "chave": v.key,
                    "valor": if v.secret && !v.value.is_empty() { MASCARA } else { v.value.as_str() },
                    "descricao": v.description.clone().unwrap_or_default(),
                    "secreto": v.secret,
                })
            })
            .collect();
        self.data.sincronizando_grade = true;
        let _ = data_set(ui, cds).load_json(&serde_json::Value::Array(linhas));
        self.data.sincronizando_grade = false;
    }
    // #endregion

    // #region Grade → coleção
    // Lê a grade: linhas sem chave ficam de fora; a máscara mantém o valor guardado
    fn ler_grade(&self, ui: &Ui, nivel: Nivel) -> Vec<Variavel> {
        let (cds, ..) = self.partes_grade(nivel);
        let antigas = self.variaveis_do_nivel(ui, nivel);
        let v = view(ui, cds);
        let mut lista: Vec<Variavel> = Vec::new();
        for i in 0..v.record_count() {
            let texto = |c: &str| v.text_at(i, c).unwrap_or_default();
            let chave = texto("chave").trim().to_string();
            if chave.is_empty() || lista.iter().any(|x| x.key == chave) {
                continue;
            }
            let id = texto("id");
            let antiga = antigas.iter().find(|a| (!id.is_empty() && a.id == id) || a.key == chave);
            let secreta = v.value_at(i, "secreto").ok().and_then(|x| x.as_bool()).unwrap_or(false);
            let mut valor = texto("valor");
            if valor == MASCARA {
                valor = antiga.map(|a| a.value.clone()).unwrap_or_default();
            }
            let descricao = Some(texto("descricao").trim().to_string()).filter(|d| !d.is_empty());
            lista.push(Variavel {
                id: antiga.map_or_else(modelo::novo_id, |a| a.id.clone()),
                key: chave,
                value: valor,
                secret: secreta,
                description: descricao,
            });
        }
        lista
    }

    // A grade mudou: grava no nível e atualiza o texto (sem recarregar a grade)
    pub(super) fn grade_mudou(&mut self, ui: &mut Ui, nivel: Nivel) {
        if self.data.sincronizando_grade {
            return;
        }
        let novas = self.ler_grade(ui, nivel);
        let mudou = match nivel {
            Nivel::Globais => troca(&mut self.data.banco.globals, novas.clone()),
            Nivel::Ambiente => self.alterar_ambiente(|a| troca(&mut a.variables, novas.clone())),
            Nivel::Pasta => self.gravar_lista_pasta(ui, novas.clone()),
        };
        if !mudou {
            return;
        }
        self.agendar_gravacao(ui);
        // O texto igual à coleção não volta a mexer na grade (o change dele não acha mudança)
        let (_, _, editor, _) = self.partes_grade(nivel);
        editor.set_text(ui, pares::escrever_variaveis(&novas));
    }
    // #endregion

    // #region Botões
    // + Variável: uma linha nova, pronta para digitar a chave
    pub(super) fn nova_variavel(&mut self, ui: &mut Ui, nivel: Nivel) {
        let (cds, grade, editor, texto) = self.partes_grade(nivel);
        if texto.checked(ui) {
            let atual = editor.text(ui);
            let novo = if atual.trim().is_empty() { "nova = ".to_string() } else { format!("{}\nnova = ", atual.trim_end()) };
            editor.set_text(ui, novo);
            ui.set_focus(editor.id());
            return;
        }
        let mut ds = data_set(ui, cds);
        let _ = ds.append();
        ui.set_focus(grade.id());
    }

    // Excluir: tira a linha atual da grade (e da coleção)
    pub(super) fn excluir_variavel(&mut self, ui: &mut Ui, nivel: Nivel) {
        let (cds, ..) = self.partes_grade(nivel);
        if view(ui, cds).record_count() == 0 {
            return;
        }
        let _ = data_set(ui, cds).delete();
        self.grade_mudou(ui, nivel);
    }

    // Editar como texto: troca a grade pelo editor (e volta)
    pub(super) fn alternar_texto_variaveis(&mut self, ui: &mut Ui, nivel: Nivel, texto: bool) {
        let (_, grade, editor, _) = self.partes_grade(nivel);
        if !texto {
            self.encher_grade(ui, nivel);
        }
        grade.set_visible(ui, !texto);
        editor.set_visible(ui, texto);
    }
    // #endregion

    // #region Autocompletar e dica
    // Depois de {{: as variáveis que valem aqui, com o valor e o nível; diz se mostrou
    pub(super) fn completar_variaveis(
        &mut self,
        ui: &mut Ui,
        editor: crate::generated::CodeEditor,
        cursor: i64,
    ) -> Result<bool, String> {
        let texto = editor.text(ui);
        let Some((digitado, inicio)) = pares::chave_em_digitacao(&texto, cursor.max(0) as usize) else {
            return Ok(false);
        };
        let Some(id) = self.data.atual.clone() else {
            return Ok(false);
        };
        let digitado = digitado.to_lowercase();
        // O editor já pode ter fechado as chaves: não repete o "}}"
        let fecha = if texto.chars().skip(cursor.max(0) as usize).take(2).collect::<String>() == "}}" { "" } else { "}}" };
        let itens: Vec<_> = montagem::variaveis_visiveis(&self.data.banco, &id)
            .into_iter()
            .filter(|v| v.chave.to_lowercase().starts_with(&digitado))
            .map(|v| crate::generated::components::Suggestion {
                label: v.chave.clone(),
                detail: format!(
                    "{} · {}{}",
                    crate::compartilhado::texto::valor(&v.valor),
                    v.origem,
                    v.descricao.map(|d| format!(" · {d}")).unwrap_or_default()
                ),
                insert: format!("{}{fecha}", v.chave),
                kind: "variable".into(),
            })
            .collect();
        if itens.is_empty() {
            return Ok(false);
        }
        editor.show_suggestions(ui, itens, inicio as i64)?;
        Ok(true)
    }

    // A dica da URL: o valor de cada {{}} e de onde vem
    pub(super) fn atualizar_dica_url(&mut self, ui: &mut Ui) {
        let Some(id) = self.data.atual.clone() else {
            return;
        };
        let url = self.edtUrl.text(ui);
        let linhas = montagem::explicar_variaveis(&self.data.banco, &id, &url);
        let dica = if linhas.is_empty() {
            "Endereço da requisição. Use {{variável}} do ambiente, da pasta ou das globais.".to_string()
        } else {
            linhas.join("\n")
        };
        self.edtUrl.set_hint(ui, dica);
    }
    // #endregion
}
