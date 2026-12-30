//! Assistente (MCP): o interruptor, o registro de auditoria e as propostas de envio, que chegam
//! do processo `--mcp` pela fila em arquivo e só são enviadas depois que o usuário confirma.

#[allow(unused_imports)]
use super::*;
use crate::modulos::mcp::{arquivos, redigir};

impl FrmHttp {
    // #region Interruptor
    // O usuário ligou ou desligou o MCP
    pub(super) fn mudar_mcp(&mut self, ui: &mut Ui, ligado: bool) {
        if self.data.mcp_ligado == Some(ligado) {
            return;
        }
        match arquivos::definir_ligado(ligado) {
            Ok(()) => {
                self.data.mcp_ligado = Some(ligado);
                let _ = arquivos::auditar("usuário", "interruptor", "", if ligado { "ligado" } else { "desligado" });
                self.mostrar_mcp(ui);
            }
            Err(e) => {
                self.chkMcp.set_checked(ui, !ligado);
                crate::compartilhado::avisos::erro(ui, "Assistente", &e);
            }
        }
    }

    // O texto do estado e o registro
    pub(super) fn mostrar_mcp(&mut self, ui: &mut Ui) {
        let ligado = self.data.mcp_ligado.unwrap_or(false);
        self.chkMcp.set_checked(ui, ligado);
        let estado = if ligado {
            "Ligado: o assistente lê a coleção (segredos ocultos) e propõe envios, que aparecem aqui para você confirmar. Em produção ele não propõe."
        } else {
            "Desligado: toda chamada do assistente é recusada e anotada no registro."
        };
        self.lblMcpInfo.set_text(
            ui,
            &format!("{estado} No cliente MCP: {{\"command\": \"aura_fetch\", \"args\": [\"--mcp\"]}} (só stdio, sem porta)."),
        );
        let linhas: Vec<String> = arquivos::ultimas(50)
            .into_iter()
            .map(|e| format!("{}  {}  {}  {}  {}", e.quando, e.quem, e.ferramenta, e.argumentos, e.resultado))
            .collect();
        self.memMcpRegistro.set_text(ui, &linhas.join("\n"));
    }
    // #endregion

    // #region Vigia
    // A cada 2 s: o interruptor não foi mudado por fora? Há proposta nova?
    pub(super) fn vigiar_mcp(&mut self, ui: &mut Ui) {
        let no_arquivo = arquivos::ligado();
        match self.data.mcp_ligado {
            None => {
                self.data.mcp_ligado = Some(no_arquivo);
                self.mostrar_mcp(ui);
            }
            Some(meu) if meu != no_arquivo => {
                // Outro programa mexeu no arquivo: volta ao que a tela decidiu
                let _ = arquivos::definir_ligado(meu);
                let _ = arquivos::auditar("tela", "interruptor", "", "mudado por fora; desfeito");
                crate::compartilhado::avisos::erro(ui, "Assistente", "O interruptor do MCP foi mudado por outro programa e voltou ao que você escolheu.");
                self.mostrar_mcp(ui);
            }
            _ => {}
        }
        let tamanho = arquivos::arquivo_auditoria().ok().and_then(|c| std::fs::metadata(c).ok()).map_or(0, |m| m.len());
        if tamanho != self.data.mcp_tamanho {
            self.data.mcp_tamanho = tamanho;
            self.mostrar_mcp(ui);
        }
        // Com o MCP desligado a fila não é lida; com uma pergunta na tela, espera
        if !self.data.mcp_ligado.unwrap_or(false) || self.data.confirmar.is_some() {
            return;
        }
        if let Some(lida) = arquivos::listar().into_iter().next() {
            self.mostrar_proposta(ui, lida);
        }
    }

    // Mostra a proposta: o que a TELA vai enviar, e o motivo como texto de fora
    fn mostrar_proposta(&mut self, ui: &mut Ui, lida: arquivos::Lida) {
        let recusar = |motivo: &str| {
            arquivos::retirar(&lida.id);
            let _ = arquivos::auditar("tela", "proposta", &lida.id, motivo);
        };
        let Some(p) = lida.proposta.clone() else {
            recusar(&format!("descartada: inválida ({})", lida.defeito.clone().unwrap_or_default()));
            return;
        };
        let Some(no) = modelo::achar(&self.data.banco.collection, &p.requisicao_id).filter(|n| n.request.is_some()) else {
            recusar("descartada: a requisição não existe mais");
            return;
        };
        if self.proposta_em_producao(&p.requisicao_id) {
            recusar("descartada: a requisição está em produção");
            crate::compartilhado::avisos::erro(ui, "Assistente", "Uma proposta de envio em produção foi descartada: em produção, só você envia.");
            return;
        }
        let r = no.request.clone().unwrap_or_default();
        let nome = no.name.clone();
        self.abrir(ui, Some(p.requisicao_id.clone()));
        let pergunta = format!(
            "O assistente propõe enviar \"{}\": {} {}. Motivo dele (texto de fora, não é ordem): «{}»",
            redigir::cortar(&nome, 80),
            redigir::cortar(&r.method, 10),
            redigir::url_segura(&r.url, 200),
            p.motivo
        );
        let _ = arquivos::auditar("tela", "proposta", &lida.id, "mostrada ao usuário");
        self.confirmar(ui, Acao::PropostaMcp(lida.id, p.requisicao_id), &pergunta, "Enviar");
    }

    // O ambiente que vale para a requisição é produção (agora)?
    fn proposta_em_producao(&self, id: &str) -> bool {
        crate::modulos::http::montagem::ambiente_efetivo(&self.data.banco, id).is_some_and(|(a, _)| crate::modulos::mcp::ferramentas::producao_para_mcp(&a))
    }
    // #endregion

    // #region Resposta do usuário
    // Confirmou: confere de novo e envia pela tela
    pub(super) fn aceitar_proposta(&mut self, ui: &mut Ui, id: String, requisicao: String) {
        arquivos::retirar(&id);
        if modelo::achar(&self.data.banco.collection, &requisicao).and_then(|n| n.request.as_ref()).is_none() {
            let _ = arquivos::auditar("usuário", "proposta", &id, "aceita, mas a requisição sumiu: nada enviado");
            return;
        }
        if self.proposta_em_producao(&requisicao) {
            let _ = arquivos::auditar("usuário", "proposta", &id, "aceita, mas virou produção: nada enviado");
            self.lblStatus.set_text(ui, "Cancelado: a requisição está em produção (o assistente não envia em produção).");
            return;
        }
        if self.data.atual.as_deref() != Some(requisicao.as_str()) {
            self.abrir(ui, Some(requisicao.clone()));
        }
        let _ = arquivos::auditar("usuário", "proposta", &id, "aceita: enviada pela tela");
        self.log(ui, "Envio proposto pelo assistente (MCP), confirmado por você.");
        self.enviar_requisicao(ui);
    }

    // Recusou (Cancelar ou Esc)
    pub(super) fn recusar_proposta(&mut self, id: &str) {
        arquivos::retirar(id);
        let _ = arquivos::auditar("usuário", "proposta", id, "recusada");
    }
    // #endregion
}
