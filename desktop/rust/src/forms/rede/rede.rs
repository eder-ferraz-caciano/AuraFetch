//! Tela da Rede: ping, porta TCP, DNS e IP público num lugar só. Cada consulta roda em
//! segundo plano e escreve o resultado no quadro de baixo.

use aylis::prelude::handles::Handle;
#[allow(unused_imports)]
use aylis::prelude::*;

use crate::compartilhado::estados::{self, Estado};

use crate::generated::{Button, FrmRede, Memo};
use crate::modulos::rede::{consultas, ping};

// #region Estado
/// A tela não guarda estado: tudo vem dos campos.
#[derive(Default)]
pub struct Data {}
// #endregion

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmRede {
    // #region Consultas
    // Quatro pings no host e o tempo médio
    pub fn btnPing_click(&mut self, ui: &mut Ui, sender: Button) {
        let host = self.edtHost.text(ui);
        crate::generated::principal::lembrar(ui, "rede.host", &host);
        let trabalho = move || {
            ping::pingar(&host, 4).map(|(saida, media)| match media {
                Some(media) => format!("Média: {}\n\n{saida}", ping::ms(media)),
                None => saida,
            })
        };
        self.rodar(ui, sender, "Pingando…", trabalho);
    }

    // Abre a porta TCP do campo
    pub fn btnPorta_click(&mut self, ui: &mut Ui, sender: Button) {
        let host = self.edtHost.text(ui);
        crate::generated::principal::lembrar(ui, "rede.host", &host);
        // Porta vazia: usa a da URL (http://h:47380/x → 47380; https → 443)
        if self.edtPorta.text(ui).trim().is_empty()
            && let Some(p) = crate::compartilhado::rede::porta_do_host(&host)
        {
            self.edtPorta.set_text(ui, p.to_string());
        }
        let porta = match ping::ler_porta(&self.edtPorta.text(ui)) {
            Ok(porta) => porta,
            Err(erro) => {
                // O erro no lugar do resultado (o resultado antigo não fica)
                self.memResultado.set_text(ui, format!("✖ {erro}"));
                return;
            }
        };
        let trabalho = move || {
            ping::testar_porta(&host, porta).map(|tempo| {
                format!(
                    "✔ {} aberta ({})",
                    crate::compartilhado::rede::host_porta(
                        &crate::compartilhado::rede::ler_host(&host)
                            .unwrap_or_else(|_| host.clone()),
                        porta
                    ),
                    ping::ms(tempo)
                )
            })
        };
        self.rodar(ui, sender, "Conectando…", trabalho);
    }

    // Consulta o registro DNS escolhido
    pub fn btnDns_click(&mut self, ui: &mut Ui, sender: Button) {
        let host = self.edtHost.text(ui);
        crate::generated::principal::lembrar(ui, "rede.host", &host);
        let indice = usize::try_from(self.cmbTipoDns.item_index(ui)).unwrap_or(0);
        let tipo = consultas::TIPOS_DNS.get(indice).copied().unwrap_or("A");
        self.rodar(ui, sender, "Consultando o DNS…", move || {
            consultas::consultar_dns(&host, tipo)
        });
    }

    // Mostra o IP público desta máquina
    pub fn btnMeuIp_click(&mut self, ui: &mut Ui, sender: Button) {
        self.rodar(
            ui,
            sender,
            "Consultando o IP público…",
            consultas::ip_publico,
        );
    }

    // Enter no host: Ping
    pub fn edtHost_keyDown(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Edit,
        value: aylis::prelude::KeyEvent,
    ) {
        crate::compartilhado::teclas::enter_clica(ui, &value, self.btnPing.id());
    }

    // Enter na porta: Testar porta
    pub fn edtPorta_keyDown(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Edit,
        value: aylis::prelude::KeyEvent,
    ) {
        crate::compartilhado::teclas::enter_clica(ui, &value, self.btnPorta.id());
    }
    // #endregion

    // #region Auxiliares
    // Roda a consulta em segundo plano com o botão desligado e escreve o resultado
    fn rodar(
        &self,
        ui: &mut Ui,
        botao: Button,
        aviso: &str,
        trabalho: impl FnOnce() -> Result<String, String> + Send + 'static,
    ) {
        let memo: Memo = self.memResultado;
        memo.set_text(ui, aviso);
        botao.set_enabled(ui, false);
        ui.background(self.form.id(), trabalho, move |ui, resultado| {
            botao.set_enabled(ui, true);
            memo.set_text(ui, resultado.unwrap_or_else(|erro| format!("✖ {erro}")));
        });
    }
    // #endregion

    // O resultado chegou: troca o estado vazio pelo texto (vazio de novo, volta o aviso)
    pub fn memResultado_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Memo,
        value: String,
    ) {
        let estado = if value.trim().is_empty() {
            Estado::Vazio {
                titulo: "Nenhum teste ainda",
                texto: "Informe um host, IP ou URL acima e use Ping, Testar porta ou Consultar DNS.",
                icone: "material:lan",
            }
        } else {
            Estado::Pronto
        };
        estados::mostrar(ui, self.estVazio.id(), self.memResultado.id(), estado);
    }

    // Ao aparecer: os campos vazios voltam com o último valor usado
    pub fn frmRede_show(&mut self, ui: &mut Ui, _sender: crate::generated::Form) {
        ui.poster().post(crate::generated::principal::restaurar_campos);
    }
}
