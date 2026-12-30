//! Tela ZPL / DPL: editor de código de etiqueta com a lista de elementos (mover e trocar o
//! texto), prévia local do layout, prévia exata opcional pelo Labelary e impressão por TCP.

use aylis::prelude::handles::Handle;
#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::{Button, FrmZplDpl, Label};
use crate::modulos::etiquetas::elementos::{self, Elemento, Linguagem, Tipo};
use crate::modulos::etiquetas::{conversao, dpl, impressao, modelos, previa, zpl};

// #region Estado
/// Os elementos lidos do código e o escolhido na lista.
#[derive(Default)]
pub struct Data {
    lista: Vec<Elemento>,
    escolhido: Option<usize>,
    /// O último código que a própria tela escreveu: o change dele chega depois (adiado) e não
    /// deve ler de novo.
    escrito: String,
    /// A linguagem em que a lista foi lida (para converter ao trocar).
    lida_em: Option<Linguagem>,
}

/// O lugar de um elemento que sobrevive a reler o código: se é configuração e a posição entre
/// os do mesmo grupo (o ^CI28 entra na frente e muda os índices, mas não a ordem dos campos).
type Lugar = (bool, usize);

// O lugar do elemento `indice` na lista
fn lugar(lista: &[Elemento], indice: usize) -> Option<Lugar> {
    let config = lista.get(indice)?.tipo == Tipo::Config;
    let ordem = lista[..indice]
        .iter()
        .filter(|e| (e.tipo == Tipo::Config) == config)
        .count();
    Some((config, ordem))
}

// O índice de um lugar na lista (relida)
fn indice_do_lugar(lista: &[Elemento], (config, ordem): Lugar) -> Option<usize> {
    lista
        .iter()
        .enumerate()
        .filter(|(_, e)| (e.tipo == Tipo::Config) == config)
        .nth(ordem)
        .map(|(i, _)| i)
}
// #endregion

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmZplDpl {
    // #region Código
    // Trocar a linguagem mostra a referência dela e converte a etiqueta que estava no editor
    pub fn cmbLinguagem_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::ComboBox,
        _value: String,
    ) {
        let nova = self.linguagem(ui);
        self.memReferencia.set_text(ui, modelos::referencia(nova));
        self.esquecer_escolha(ui);
        let antiga = self.data.lida_em;
        let codigo = self.memCodigo.text(ui);
        let converter = antiga.is_some_and(|a| a != nova) && conversao::parece(&codigo) == antiga;
        if !converter {
            self.ler(ui);
            return;
        }
        let (largura, altura) = self.tamanho_cm(ui);
        let antes = self.data.lista.len();
        let feito = conversao::converter(&self.data.lista, nova, largura, altura);
        self.data.escrito = feito.codigo.clone();
        self.memCodigo.set_text(ui, feito.codigo);
        self.ler(ui);
        let nomes = |l: Linguagem| if l == Linguagem::Zpl { "ZPL" } else { "DPL" };
        // Se a contagem mudou (início/fim e configurações de cada linguagem), diz as duas
        let depois = self.data.lista.len();
        let contagem = if depois == antes {
            crate::compartilhado::texto::plural(depois, "elemento", "elementos")
        } else {
            format!(
                "{} viraram {depois}: início, fim e configurações próprios de {}",
                crate::compartilhado::texto::plural(antes, "elemento", "elementos"),
                nomes(nova)
            )
        };
        let mut situacao = format!(
            "✔ Convertido de {} para {} ({contagem})",
            antiga.map_or("", nomes),
            nomes(nova)
        );
        for aviso in feito.avisos {
            situacao.push_str(&format!(" · ⚠ {aviso}"));
        }
        self.lblSituacao.set_text(ui, situacao);
    }

    // A tela mudou de tamanho: as três colunas dividem a largura (código 32%, elementos 26%,
    // prévia o resto), para a prévia não sumir em janelas estreitas
    pub fn frmZplDpl_resize(&mut self, ui: &mut Ui, _sender: crate::generated::Form) {
        let largura = ui
            .absolute_rect(self.form.id())
            .map_or(0.0, |r| r.width as f64);
        if largura > 0.0 {
            // A prévia (SVG, escala) fica com uns 160 px no mínimo: o código cede até 200
            let codigo = (largura * 0.32).min(largura - 218.0 - 176.0).max(200.0);
            self.pnlCodigo.set_width(ui, codigo.round());
            // 4 botões de mover e o passo precisam de uns 218 px
            self.pnlElementos
                .set_width(ui, (largura * 0.26).round().max(218.0));
        }
    }

    // Trocar o tamanho só refaz a prévia
    pub fn cmbTamanho_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::ComboBox,
        _value: String,
    ) {
        // Com uma etiqueta da linguagem escolhida no editor, o tamanho vai para o código
        // (^PW/^LL ou H/c) sem perder as edições dos campos
        let linguagem = self.linguagem(ui);
        let codigo = self.memCodigo.text(ui);
        if conversao::parece(&codigo) == Some(linguagem) {
            let (largura, altura) = self.tamanho_cm(ui);
            let resumo =
                conversao::aplicar_tamanho(&mut self.data.lista, linguagem, largura, altura);
            self.reescrever(ui);
            self.lblSituacao
                .set_text(ui, format!("✔ Tamanho aplicado ao código: {resumo}"));
        } else {
            self.desenhar(ui);
        }
    }

    // Põe o modelo de exemplo do tamanho escolhido
    pub fn btnModelo_click(&mut self, ui: &mut Ui, _sender: Button) {
        let (largura, altura) = self.tamanho_cm(ui);
        let codigo = modelos::modelo(self.linguagem(ui), largura, altura);
        self.esquecer_escolha(ui);
        self.data.escrito = codigo.clone();
        self.memCodigo.set_text(ui, codigo);
        self.ler(ui);
    }

    // O código mudou pelo teclado: lê os elementos de novo
    pub fn memCodigo_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::CodeEditor,
        value: String,
    ) {
        if value != self.data.escrito {
            self.ler(ui);
        }
    }
    // #endregion

    // #region Elementos
    // Escolher um elemento põe o dado dele no campo e destaca na prévia
    pub fn lstElementos_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::ListBox,
        _value: String,
    ) {
        self.data.escolhido = usize::try_from(self.lstElementos.item_index(ui)).ok();
        let dado = self
            .data
            .escolhido
            .and_then(|i| self.data.lista.get(i))
            .map(|e| e.dado.clone())
            .unwrap_or_default();
        self.edtDado.set_text(ui, dado);
        self.liberar_dado(ui);
        self.desenhar(ui);
    }

    // Trocar o texto do elemento escolhido reescreve o código
    pub fn edtDado_change(&mut self, ui: &mut Ui, _sender: crate::generated::Edit, value: String) {
        let Some(e) = self.data.escolhido.and_then(|i| self.data.lista.get_mut(i)) else {
            return;
        };
        // Code 128 só codifica ASCII: o caractere que não entra vira erro, não some
        if e.tipo == Tipo::Barras {
            if let Some(c) = value
                .chars()
                .find(|c| !c.is_ascii() || c.is_ascii_control())
            {
                let mostrar = crate::compartilhado::texto::caractere(c);
                self.lblSituacao.set_text(
                    ui,
                    format!("✖ O código de barras (Code 128) aceita só letras sem acento, números e símbolos ASCII: \"{mostrar}\" não entra."),
                );
                return;
            }
        }
        if matches!(e.tipo, Tipo::Texto | Tipo::Barras | Tipo::Qr) && e.dado != value {
            e.dado = value;
            self.reescrever(ui);
        }
    }

    // Move o escolhido para a esquerda
    pub fn btnEsquerda_click(&mut self, ui: &mut Ui, _sender: Button) {
        self.mover(ui, -1, 0);
    }

    // Move o escolhido para cima
    pub fn btnCima_click(&mut self, ui: &mut Ui, _sender: Button) {
        self.mover(ui, 0, -1);
    }

    // Move o escolhido para baixo
    pub fn btnBaixo_click(&mut self, ui: &mut Ui, _sender: Button) {
        self.mover(ui, 0, 1);
    }

    // Move o escolhido para a direita
    pub fn btnDireita_click(&mut self, ui: &mut Ui, _sender: Button) {
        self.mover(ui, 1, 0);
    }
    // #endregion

    // #region Rede
    // Enter no campo da impressora imprime
    pub fn edtImpressora_keyDown(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Edit,
        value: KeyEvent,
    ) {
        crate::compartilhado::teclas::enter_clica(ui, &value, self.btnImprimir.id());
    }

    // Envia o código para a impressora (TCP, em segundo plano)
    pub fn btnImprimir_click(&mut self, ui: &mut Ui, sender: Button) {
        let (host, porta, codigo) = (
            self.edtImpressora.text(ui),
            self.nbxPorta.value(ui) as u16,
            self.memCodigo.text(ui),
        );
        crate::generated::principal::lembrar(ui, "etiquetas.impressora", &host);
        let rotulo: Label = self.lblSituacao;
        rotulo.set_text(ui, "Enviando…");
        sender.set_enabled(ui, false);
        ui.background(
            self.form.id(),
            move || impressao::imprimir(&host, porta, &codigo),
            move |ui, resultado| {
                sender.set_enabled(ui, true);
                rotulo.set_text(
                    ui,
                    resultado.map_or_else(
                        |erro| format!("✖ {erro}"),
                        |n| {
                            format!(
                                "✔ {} enviados",
                                crate::compartilhado::texto::plural(n, "byte", "bytes")
                            )
                        },
                    ),
                );
            },
        );
    }

    // Prévia exata pelo Labelary (manda o ZPL para api.labelary.com)
    pub fn btnLabelary_click(&mut self, ui: &mut Ui, sender: Button) {
        let codigo = self.memCodigo.text(ui);
        let (largura, altura) = self.tamanho_cm(ui);
        let (rotulo, imagem) = (self.lblSituacao, self.imgLabelary);
        rotulo.set_text(ui, "Pedindo a prévia ao Labelary…");
        sender.set_enabled(ui, false);
        ui.background(
            self.form.id(),
            move || impressao::previa_labelary(&codigo, largura, altura),
            move |ui, resultado| {
                sender.set_enabled(ui, true);
                match resultado {
                    Ok(png) => {
                        imagem.set_image_bytes(ui, &png);
                        imagem.set_visible(ui, true);
                        rotulo.set_text(ui, "✔ Prévia exata do Labelary embaixo");
                    }
                    Err(erro) => rotulo.set_text(ui, format!("✖ {erro}")),
                }
            },
        );
    }
    // #endregion

    // #region Auxiliares
    // Lê o código em elementos e atualiza lista e prévia
    fn ler(&mut self, ui: &mut Ui) {
        let codigo = self.memCodigo.text(ui);
        let antes = self.data.escolhido.and_then(|i| lugar(&self.data.lista, i));
        self.data.lida_em = Some(self.linguagem(ui));
        self.data.lista = match self.linguagem(ui) {
            Linguagem::Zpl => zpl::ler(&codigo),
            Linguagem::Dpl => dpl::ler(&codigo),
        };
        // O escolhido continua o mesmo elemento, mesmo que um novo entre na frente
        self.data.escolhido = antes.and_then(|l| indice_do_lugar(&self.data.lista, l));
        self.listar(ui);
    }

    // Modelo novo ou outra linguagem: nada escolhido e o campo do dado vazio
    fn esquecer_escolha(&mut self, ui: &mut Ui) {
        self.data.escolhido = None;
        self.lstElementos.set_item_index(ui, -1);
        self.edtDado.set_text(ui, "");
        self.liberar_dado(ui);
    }

    // O campo do dado só aceita texto quando o escolhido tem dado (texto, barras ou QR)
    fn liberar_dado(&self, ui: &mut Ui) {
        let tem_dado = self
            .data
            .escolhido
            .and_then(|i| self.data.lista.get(i))
            .is_some_and(|e| matches!(e.tipo, Tipo::Texto | Tipo::Barras | Tipo::Qr));
        self.edtDado.set_enabled(ui, tem_dado);
    }

    // Monta o código a partir dos elementos editados
    fn reescrever(&mut self, ui: &mut Ui) {
        let codigo = match self.linguagem(ui) {
            Linguagem::Zpl => zpl::montar(&self.data.lista),
            Linguagem::Dpl => dpl::montar(&self.data.lista),
        };
        self.data.escrito = codigo.clone();
        self.memCodigo.set_text(ui, codigo);
        // Relê já (o ^CI28 pode ter entrado), mantendo o mesmo elemento escolhido
        self.ler(ui);
    }

    // Move o escolhido o passo do campo, na direção dada
    fn mover(&mut self, ui: &mut Ui, dx: i32, dy: i32) {
        let passo = self.nbxPasso.value(ui) as i32;
        if let Some(e) = self.data.escolhido.and_then(|i| self.data.lista.get_mut(i)) {
            elementos::mover(e, dx * passo, dy * passo);
            self.reescrever(ui);
        }
    }

    // Enche a lista (mantendo a escolha) e refaz a prévia
    fn listar(&self, ui: &mut Ui) {
        let itens: Vec<String> = self.data.lista.iter().map(elementos::rotulo).collect();
        self.lstElementos.set_items(ui, &itens);
        if let Some(i) = self.data.escolhido {
            self.lstElementos.set_item_index(ui, i as i64);
        }
        // Código da outra linguagem não é lido como "? ^XA": avisa em vez de contar elementos
        let atual = self.linguagem(ui);
        let codigo = self.memCodigo.text(ui);
        // Imprimir e a prévia exata só com código no editor
        let tem_codigo = !codigo.trim().is_empty();
        self.btnImprimir.set_enabled(ui, tem_codigo);
        self.btnLabelary
            .set_enabled(ui, tem_codigo && atual == Linguagem::Zpl);
        let situacao = match conversao::parece(&codigo) {
            Some(outra) if outra != atual => {
                let (de, para) = if outra == Linguagem::Zpl {
                    ("ZPL", "DPL")
                } else {
                    ("DPL", "ZPL")
                };
                format!(
                    "⚠ O código está em {de}, não em {para}: escolha {de} para editar, ou Inserir modelo para começar em {para}."
                )
            }
            None if tem_codigo => format!(
                "⚠ Não reconheci ZPL nem DPL neste código: ZPL começa com ^XA e campos ^FO…^FS; DPL começa com <STX>L. Use Inserir modelo para ver um exemplo."
            ),
            _ => crate::compartilhado::texto::plural(itens.len(), "elemento", "elementos"),
        };
        self.lblSituacao.set_text(ui, situacao);
        self.desenhar(ui);
    }

    // Desenha a prévia local no tamanho do código (ou do combo)
    fn desenhar(&self, ui: &mut Ui) {
        let (largura_cm, altura_cm) = self.tamanho_cm(ui);
        let config = |chave: &str| {
            self.data
                .lista
                .iter()
                .find(|e| e.chave == chave)
                .and_then(|e| e.valor.parse::<i32>().ok())
        };
        let largura = config("PW")
            .or(config("c").map(|pol| pol * 203))
            .unwrap_or(modelos::dots(largura_cm));
        let altura = config("LL")
            .or(config("H"))
            .unwrap_or(modelos::dots(altura_cm));
        let svg = previa::svg(
            &self.data.lista,
            largura.max(80),
            altura.max(80),
            self.data.escolhido,
        );
        if let Some(controle) = ui.get_mut::<Svg>(self.svgPrevia.id()) {
            let _ = controle.set_svg(&svg);
        }
        ui.invalidate();
    }

    // A linguagem do combo
    fn linguagem(&self, ui: &Ui) -> Linguagem {
        if self.cmbLinguagem.item_index(ui) == 1 {
            Linguagem::Dpl
        } else {
            Linguagem::Zpl
        }
    }

    // O tamanho do combo, em cm
    fn tamanho_cm(&self, ui: &Ui) -> (f64, f64) {
        let i = usize::try_from(self.cmbTamanho.item_index(ui)).unwrap_or(0);
        let (_, l, a) = modelos::TAMANHOS
            .get(i)
            .copied()
            .unwrap_or(modelos::TAMANHOS[0]);
        (l, a)
    }
    // #endregion

    // Ao aparecer: os campos vazios voltam com o último valor usado
    pub fn frmZplDpl_show(&mut self, ui: &mut Ui, _sender: crate::generated::Form) {
        ui.poster().post(crate::generated::principal::restaurar_campos);
    }
}
