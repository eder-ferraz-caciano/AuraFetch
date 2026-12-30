//! Detecção, zonas, alertas, foto do vídeo e qualidade: os auxiliares da tela do RTSP (os
//! handlers ficam em `rtsp.rs`, onde o aylis-tool os procura).

#[allow(unused_imports)]
use super::*;



use crate::modulos::deteccao::classes::Filtro;
use crate::modulos::deteccao::trabalhador::{self, Ajustes};
use crate::modulos::deteccao::{alertas, cpu, eventos, modelo, motor, zonas};
use crate::modulos::rtsp::quadros;

use super::sobreposicao;

/// O prazo do segundo clique nas confirmações de apagar.
const PRAZO_CONFIRMAR_MS: u64 = 5000;

/// Depois de quantos segundos sem análise nova a tela tira as caixas e diz que o vídeo parou.
const SEM_VIDEO_SEGUNDOS: f32 = 2.0;

/// Threads do ONNX Runtime (a máquina tem mais; o vídeo e a tela ficam com o resto).
const THREADS_DO_MODELO: usize = 4;

// #region Abertura
impl FrmRtsp {
    // Liga a pintura por cima do vídeo e carrega o histórico de alertas
    pub(super) fn preparar_deteccao(&mut self, ui: &mut Ui) {
        quadros::instalar();
        let desenho = self.data.sobreposicao.clone();
        ui.on_paint(self.vidCamera.id(), move |canvas, ctx, normal| {
            normal(canvas, ctx);
            if let Ok(s) = desenho.lock() {
                sobreposicao::pintar(canvas, ctx.rect, &s);
            }
        });
        self.data.cpu = Some(cpu::Medidor::novo());
        self.mostrar_eventos(ui);
        if let Err(erro) = zonas::esconder_senhas(crate::modulos::rtsp::endereco::esconder_url) {
            eprintln!("aurafetch[zonas] {erro}");
        }
        // Sem câmera aberta ainda não há zonas: a dica e o Apagar já no estado certo
        self.mostrar_dica_zonas(ui, 0);
    }
}
// #endregion

// #region Liga e desliga
impl FrmRtsp {
    // Os ajustes da tela (filtro, confiança) para o trabalhador
    pub(super) fn ajustes_da_tela(&self, ui: &Ui) -> Ajustes {
        Ajustes {
            filtro: Filtro {
                pessoas: self.chkPessoas.checked(ui),
                veiculos: self.chkVeiculos.checked(ui),
                animais: self.chkAnimais.checked(ui),
                outros: self.chkOutros.checked(ui),
            },
            limiar: (self.trkConfianca.value(ui) / 100.0) as f32,
            ..Ajustes::default()
        }
    }

    // Abre o modelo (fora da tela: leva um tempo) e começa a detectar
    pub(super) fn ligar_deteccao(&mut self, ui: &mut Ui) {
        let arquivo = match modelo::conferido() {
            Ok(a) => a,
            Err(erro) => {
                self.chkDetectar.set_checked(ui, false);
                self.lblDetStatus.set_text(ui, format!("✖ {erro}"));
                self.lblDetStatus.set_hint(ui, erro.clone());
                crate::compartilhado::avisos::erro(ui, "Detecção não ligou", &erro);
                return;
            }
        };
        let ajustes = self.ajustes_da_tela(ui);
        // Já aberto antes (e o arquivo conferido de novo acima): começa na hora
        if let Some(m) = self.data.motor_guardado.take() {
            self.data.geracao_deteccao += 1;
            self.data.deteccao = Some(trabalhador::iniciar(m, quadros::ultimo, ajustes));
            self.tmrDeteccao.set_enabled(ui, true);
            self.lblDetStatus.set_text(ui, "Ligada: esperando o vídeo…");
            return;
        }
        self.lblDetStatus
            .set_text(ui, "Abrindo o modelo (YOLOX-tiny, no computador)…");
        let dono = self.form.id();
        self.data.geracao_deteccao += 1;
        let geracao = self.data.geracao_deteccao;
        self.data.abrindo_modelo = true;
        ui.background(
            dono,
            move || motor::abrir(&arquivo, THREADS_DO_MODELO),
            move |ui, aberto| {
                ui.with_form::<FrmRtsp>(dono, move |form, ui| {
                    // Desligou (ou religou) enquanto abria: este resultado não vale
                    if geracao != form.data.geracao_deteccao || !form.chkDetectar.checked(ui) {
                        return;
                    }
                    form.data.abrindo_modelo = false;
                    match aberto {
                        Ok(m) => {
                            form.data.deteccao =
                                Some(trabalhador::iniciar(Box::new(m), quadros::ultimo, ajustes));
                            form.tmrDeteccao.set_enabled(ui, true);
                            form.lblDetStatus.set_text(ui, "Ligada: esperando o vídeo…");
                        }
                        Err(erro) => {
                            form.chkDetectar.set_checked(ui, false);
                            form.lblDetStatus.set_text(ui, format!("✖ {erro}"));
                            crate::compartilhado::avisos::erro(ui, "Detecção não ligou", &erro);
                        }
                    }
                });
            },
        );
    }

    // Para a detecção e tira as caixas da tela
    pub(super) fn desligar_deteccao(&mut self, ui: &mut Ui) {
        // Nada rodando nem abrindo (o liga falhou e desmarcou): o erro fica na tela
        let ativa = self.data.deteccao.is_some() || self.data.abrindo_modelo;
        self.data.abrindo_modelo = false;
        if !ativa {
            return;
        }
        self.data.geracao_deteccao += 1;
        if let Some(mut t) = self.data.deteccao.take() {
            self.data.motor_guardado = t.devolver();
        }
        // O que o trabalhador alocou volta ao sistema (senão o RSS só sobe a cada ciclo)
        crate::compartilhado::memoria::devolver_ao_sistema();
        self.tmrDeteccao.set_enabled(ui, false);
        if let Ok(mut s) = self.data.sobreposicao.lock() {
            s.caixas.clear();
        }
        self.lblDetStatus.set_text(
            ui,
            "Desligada. Tudo roda neste computador: nenhum quadro sai da máquina.",
        );
        ui.request_repaint();
    }

    // Os ajustes mudaram: o trabalhador usa os novos no próximo quadro
    pub(super) fn aplicar_ajustes(&mut self, ui: &mut Ui) {
        let ajustes = self.ajustes_da_tela(ui);
        self.lblConfianca.set_text(
            ui,
            format!("Confiança mínima: {:.0}%", ajustes.limiar * 100.0),
        );
        if let Some(t) = &self.data.deteccao
            && let Ok(mut a) = t.ajustes.lock()
        {
            *a = ajustes;
        }
    }
}
// #endregion

// #region Resultado
impl FrmRtsp {
    // A cada tique: as caixas para a pintura, o status (fps, ms, CPU) e os alertas
    pub(super) fn atualizar_deteccao(&mut self, ui: &mut Ui) {
        let Some(t) = &self.data.deteccao else {
            return;
        };
        let Ok(r) = t.resultado.lock().map(|g| g.clone()) else {
            return;
        };
        let uso = self.data.cpu.as_mut().map_or(0.0, |m| m.ler());
        // Sem vídeo aberto (parado, recusado, caiu de vez): diz isso, sem contar tempo
        let analise_recente = r
            .quando
            .is_some_and(|q| q.elapsed().as_secs_f32() <= SEM_VIDEO_SEGUNDOS);
        if !self.data.ao_vivo && !self.data.conectando && !analise_recente {
            if let Ok(mut s) = self.data.sobreposicao.lock() {
                s.caixas.clear();
            }
            ui.request_repaint();
            self.lblDetStatus
                .set_text(ui, "Ligada, mas sem vídeo: clique em Ver ao vivo para analisar.");
            return;
        }
        // Sem análise nova há um tempo (o vídeo parou, caiu ou trocou): as caixas antigas
        // não podem ficar por cima do vídeo que está na tela
        let parado = r
            .quando
            .map(|q| q.elapsed().as_secs_f32())
            .filter(|s| *s > SEM_VIDEO_SEGUNDOS);
        if let Some(segundos) = parado {
            if let Ok(mut s) = self.data.sobreposicao.lock() {
                s.caixas.clear();
            }
            ui.request_repaint();
            self.lblDetStatus.set_text(
                ui,
                format!("Ligada: sem vídeo novo há {segundos:.0} s — esperando o vídeo…"),
            );
            return;
        }
        if let Ok(mut s) = self.data.sobreposicao.lock() {
            s.caixas = r.caixas.clone();
            if r.largura > 0 {
                (s.largura, s.altura) = (r.largura, r.altura);
            }
        }
        ui.request_repaint();
        let texto = match (&r.erro, r.numero) {
            (Some(erro), _) => Some(format!("✖ {erro}")),
            (None, 0) => {
                self.data.status_escrito = None;
                Some("Ligada: esperando o vídeo…".to_string())
            }
            (None, _) => self.status_do_segundo(&r, uso),
        };
        if let Some(texto) = texto {
            self.lblDetStatus.set_text(ui, texto);
        }
        if r.numero > self.data.ultimo_analisado {
            self.data.ultimo_analisado = r.numero;
            self.conferir_alertas(ui, &r);
        }
    }

    // O status com números, no máximo um por segundo: cada texto novo vira um parágrafo no
    // cache de textos do Skia (até 8192, ~20 KB cada), e os números mudando a cada tique
    // faziam a memória subir ~6 MB/min por meia hora. Uma vez por segundo, com números que
    // se repetem (arredondados, os pulados por segundo), o cache acerta e para de crescer.
    fn status_do_segundo(&mut self, r: &trabalhador::Resultado, uso: f64) -> Option<String> {
        let agora = std::time::Instant::now();
        let por_segundo = match self.data.status_escrito {
            Some((quando, _)) if quando.elapsed().as_secs_f32() < 1.0 => return None,
            Some((quando, antes)) => {
                r.descartados.saturating_sub(antes) as f64 / quando.elapsed().as_secs_f64()
            }
            None => 0.0,
        };
        self.data.status_escrito = Some((agora, r.descartados));
        Some(status(r, uso, por_segundo))
    }

    // Passa as caixas pelo vigia; cada alerta vira evento, notificação e linha do histórico
    fn conferir_alertas(&mut self, ui: &mut Ui, r: &trabalhador::Resultado) {
        let agora = self.data.relogio.elapsed().as_secs_f64();
        let zonas = self.data.sobreposicao.lock().map(|s| s.zonas.clone()).unwrap_or_default();
        let novos = self
            .data
            .vigia_alertas
            .observar(&r.caixas, &zonas, r.largura, r.altura, agora);
        let (Some(quadro), Ok(pasta)) = (r.quadro.clone(), eventos::pasta()) else {
            return;
        };
        for alerta in novos {
            let frase = alertas::frase(&alerta);
            let quando = chrono::Utc::now().timestamp();
            // A notificação já; a miniatura é gravada fora da tela
            self.ntfAlerta.set_title(ui, "AuraFetch — alerta da câmera");
            self.ntfAlerta.set_text(ui, frase.clone());
            let _ = self.ntfAlerta.show(ui);
            let (q, p, dono) = (quadro.clone(), pasta.clone(), self.form.id());
            ui.background(
                dono,
                move || {
                    eventos::gravar(&p, &frase, quando, &q.rgba, q.largura, q.altura, &alerta.caixa)
                },
                move |ui, gravado| {
                    ui.with_form::<FrmRtsp>(dono, move |form, ui| match gravado {
                        Ok(_) => form.mostrar_eventos(ui),
                        Err(erro) => form.lblDetStatus.set_text(ui, format!("✖ Alerta: {erro}")),
                    });
                },
            );
        }
    }
}

// "✔ 1 objeto · 6 análises/s · 70 ms por quadro (2 lentes) · CPU do app ~20% da máquina ·
// 8 quadros/s do vídeo sem análise", com números arredondados para os textos se repetirem: o Aylis
// guarda cada texto diferente que já desenhou (~20 KB cada)
pub(super) fn status(r: &trabalhador::Resultado, cpu: f64, pulados_por_s: f64) -> String {
    let lentes = crate::modulos::deteccao::preparo::lentes(r.largura, r.altura).len();
    let objetos = crate::compartilhado::texto::plural(r.caixas.len(), "objeto", "objetos");
    let de_5_em_5 = |v: f64| ((v / 5.0).round() * 5.0).max(5.0);
    let ms = de_5_em_5(r.ms.into());
    // Abaixo de 1 por segundo a casa decimal importa (0,4 não é zero)
    let fps = if r.fps < 0.95 {
        format!("{:.1}", r.fps)
    } else {
        format!("{:.0}", r.fps)
    };
    format!(
        "✔ {objetos} · {fps} análises/s · {ms:.0} ms por quadro ({}) · CPU do app ~{:.0}% da máquina · {:.0} quadros/s do vídeo sem análise (o modelo analisa até 8 por segundo)",
        crate::compartilhado::texto::plural(lentes, "lente", "lentes"),
        de_5_em_5(cpu),
        pulados_por_s,
    )
    .replace('.', ",")
}
// #endregion

// #region Zonas
impl FrmRtsp {
    // A chave da câmera nas zonas: host, porta e caminho (sem usuário nem senha)
    pub(super) fn chave_camera(&self, ui: &Ui) -> Option<String> {
        let e = self.camera_da_tela(ui).ok()?;
        Some(format!(
            "{}:{}{}",
            e.host,
            e.porta,
            crate::modulos::rtsp::endereco::esconder(&e.caminho)
        ))
    }

    // Carrega as zonas da câmera aberta
    pub(super) fn carregar_zonas(&mut self, ui: &mut Ui) {
        let lista = self.chave_camera(ui).map(|c| zonas::da_camera(&c)).unwrap_or_default();
        self.mostrar_dica_zonas(ui, lista.len());
        if let Ok(mut s) = self.data.sobreposicao.lock() {
            s.zonas = lista;
            s.desenhando = None;
        }
    }

    // Começa (ou cancela) o desenho de uma zona
    pub(super) fn alternar_desenho(&mut self, ui: &mut Ui) {
        self.desistir_de_apagar_zonas(ui);
        let desenhando = self
            .data
            .sobreposicao
            .lock()
            .map(|s| s.desenhando.is_some())
            .unwrap_or(false);
        if desenhando {
            if let Ok(mut s) = self.data.sobreposicao.lock() {
                s.desenhando = None;
            }
            self.btnZona.set_text(ui, "Desenhar zona");
            let n = self.data.sobreposicao.lock().map_or(0, |s| s.zonas.len());
            self.mostrar_dica_zonas(ui, n);
        } else {
            if !self.data.ao_vivo {
                self.lblZonasDica
                    .set_text(ui, "Abra o vídeo (Ver ao vivo) para desenhar a zona sobre ele.");
                return;
            }
            if let Ok(mut s) = self.data.sobreposicao.lock() {
                s.desenhando = Some(Vec::new());
            }
            self.btnZona.set_text(ui, "Cancelar");
            self.lblZonasDica.set_text(
                ui,
                "Clique nos cantos da zona sobre o vídeo; clique duplo fecha (3 cantos ou mais).",
            );
        }
        ui.request_repaint();
    }

    // Passa o tamanho do vídeo para a pintura: as zonas não dependem de a detecção ter rodado
    pub(super) fn medir_video(&self) {
        if let Some(tamanho) = quadros::tamanho()
            && let Ok(mut s) = self.data.sobreposicao.lock()
        {
            (s.largura, s.altura) = tamanho;
        }
    }

    // Um clique no vídeo durante o desenho: um canto a mais (duplo: fecha a zona)
    pub(super) fn clique_na_zona(&mut self, ui: &mut Ui, x: f32, y: f32, duplo: bool) {
        self.medir_video();
        let (largura, altura, desenhando) = match self.data.sobreposicao.lock() {
            Ok(s) => (s.largura, s.altura, s.desenhando.is_some()),
            Err(_) => return,
        };
        if !desenhando {
            return;
        }
        if largura == 0 {
            self.lblZonasDica
                .set_text(ui, "O vídeo ainda não mostrou imagem: espere ela aparecer e clique de novo.");
            return;
        }
        let rect = RectF::new(0.0, 0.0, self.vidCamera.width(ui) as f32, self.vidCamera.height(ui) as f32);
        let Some(ponto) = sobreposicao::para_fracao(rect, largura, altura, x, y) else {
            self.lblZonasDica.set_text(
                ui,
                "Esse clique caiu fora da imagem (nas faixas pretas). Clique sobre o vídeo.",
            );
            return;
        };
        let fechar = {
            let Ok(mut s) = self.data.sobreposicao.lock() else {
                return;
            };
            let pontos = s.desenhando.get_or_insert_with(Vec::new);
            if !duplo || pontos.last() != Some(&ponto) {
                pontos.push(ponto);
            }
            duplo && pontos.len() >= zonas::MINIMO_DE_PONTOS
        };
        if fechar {
            self.fechar_zona(ui);
        }
        ui.request_repaint();
    }

    // Fecha a zona desenhada, dá o nome ("Zona 2") e grava
    fn fechar_zona(&mut self, ui: &mut Ui) {
        let lista = {
            let Ok(mut s) = self.data.sobreposicao.lock() else {
                return;
            };
            let Some(pontos) = s.desenhando.take() else {
                return;
            };
            let nome = format!("Zona {}", s.zonas.len() + 1);
            s.zonas.push(zonas::Zona { nome, pontos });
            s.zonas.clone()
        };
        self.btnZona.set_text(ui, "Desenhar zona");
        self.mostrar_dica_zonas(ui, lista.len());
        if let Some(chave) = self.chave_camera(ui)
            && let Err(erro) = zonas::gravar(&chave, &lista)
        {
            self.lblZonasDica.set_text(ui, format!("✖ {erro}"));
        }
    }

    // Apaga as zonas desta câmera (o primeiro clique pede confirmação)
    pub(super) fn apagar_zonas(&mut self, ui: &mut Ui) {
        let n = self.data.sobreposicao.lock().map_or(0, |s| s.zonas.len());
        if n == 0 {
            self.mostrar_dica_zonas(ui, 0);
            return;
        }
        if self.data.apagar_zonas_pendente == 0 {
            self.data.pedidos += 1;
            let pedido = self.data.pedidos;
            self.data.apagar_zonas_pendente = pedido;
            self.data.apagar_desde = Some(std::time::Instant::now());
            self.btnApagarZonas.set_text(ui, "Confirmar");
            let dono = self.form.id();
            // Sem o segundo clique em 5 s, desiste (o botão volta a ser Apagar)
            ui.set_timeout(PRAZO_CONFIRMAR_MS, move |ui| {
                ui.with_form::<FrmRtsp>(dono, move |form, ui| {
                    if form.data.apagar_zonas_pendente == pedido {
                        form.desistir_de_apagar_zonas(ui);
                        let n = form.data.sobreposicao.lock().map_or(0, |s| s.zonas.len());
                        form.mostrar_dica_zonas(ui, n);
                    }
                });
            });
            self.lblZonasDica.set_text(
                ui,
                format!(
                    "Apagar {} desta câmera? Clique em Confirmar em até 5 s (ou espere para desistir).",
                    crate::compartilhado::texto::plural(n, "zona", "zonas")
                ),
            );
            return;
        }
        if cedo_demais(self.data.apagar_desde) {
            return;
        }
        self.desistir_de_apagar_zonas(ui);
        if let Ok(mut s) = self.data.sobreposicao.lock() {
            s.zonas.clear();
            s.desenhando = None;
        }
        self.btnZona.set_text(ui, "Desenhar zona");
        if let Some(chave) = self.chave_camera(ui) {
            let _ = zonas::gravar(&chave, &[]);
        }
        self.mostrar_dica_zonas(ui, 0);
        ui.request_repaint();
    }

    // Esquece o pedido de apagar as zonas e volta o botão
    pub(super) fn desistir_de_apagar_zonas(&mut self, ui: &mut Ui) {
        self.data.apagar_zonas_pendente = 0;
        self.btnApagarZonas.set_text(ui, "Apagar");
    }

    // A dica embaixo dos botões de zona (e Apagar só com zona para apagar)
    fn mostrar_dica_zonas(&self, ui: &mut Ui, n: usize) {
        self.btnApagarZonas.set_enabled(ui, n > 0);
        let texto = if n == 0 {
            "Sem zonas, uma pessoa em qualquer lugar da imagem gera alerta (no máximo um por minuto)."
                .to_string()
        } else {
            format!(
                "{}: alerta só com os pés de uma pessoa dentro de uma delas (no máximo um por minuto em cada zona).",
                crate::compartilhado::texto::plural(n, "zona", "zonas")
            )
        };
        self.lblZonasDica.set_text(ui, texto);
    }
}
// #endregion

// #region Histórico
impl FrmRtsp {
    // Enche a lista de alertas (o mais novo em cima) e mostra a miniatura do primeiro
    pub(super) fn mostrar_eventos(&mut self, ui: &mut Ui) {
        let Ok(pasta) = eventos::pasta() else {
            return;
        };
        let mut lista = eventos::listar(&pasta);
        lista.reverse();
        let linhas: Vec<String> = lista
            .iter()
            // O que aconteceu primeiro (com a confiança), a hora depois: numa lista estreita o
            // corte pega a hora, não a confiança
            .map(|e| format!("{} · {}", e.frase, hora(e.quando)))
            .collect();
        self.lstAlertas.set_items(ui, &linhas);
        let vazio = lista.is_empty();
        self.data.eventos = lista;
        if vazio {
            self.imgAlerta.set_visible(ui, false);
        } else {
            self.lstAlertas.set_item_index(ui, 0);
            self.mostrar_miniatura(ui, 0);
        }
        self.btnApagarAlertas.set_enabled(ui, !vazio);
    }

    // A miniatura do evento escolhido
    pub(super) fn mostrar_miniatura(&mut self, ui: &mut Ui, indice: usize) {
        let (Some(e), Ok(pasta)) = (self.data.eventos.get(indice), eventos::pasta()) else {
            return;
        };
        match std::fs::read(pasta.join(&e.miniatura)) {
            Ok(bytes) => {
                self.imgAlerta.set_image_bytes(ui, &bytes);
                self.imgAlerta.set_visible(ui, true);
            }
            Err(_) => self.imgAlerta.set_visible(ui, false),
        }
    }

    // Apaga o histórico e as miniaturas (o primeiro clique pede confirmação)
    pub(super) fn apagar_eventos(&mut self, ui: &mut Ui) {
        if self.data.apagar_alertas_pendente == 0 {
            self.data.pedidos += 1;
            let pedido = self.data.pedidos;
            self.data.apagar_alertas_pendente = pedido;
            self.data.apagar_desde = Some(std::time::Instant::now());
            self.btnApagarAlertas.set_text(ui, "Confirmar");
            let dono = self.form.id();
            ui.set_timeout(PRAZO_CONFIRMAR_MS, move |ui| {
                ui.with_form::<FrmRtsp>(dono, move |form, ui| {
                    if form.data.apagar_alertas_pendente == pedido {
                        form.data.apagar_alertas_pendente = 0;
                        form.btnApagarAlertas.set_text(ui, "Apagar tudo");
                    }
                });
            });
            crate::compartilhado::avisos::atencao(
                ui,
                "Apagar o histórico?",
                &format!(
                    "{} e as miniaturas serão apagados. Clique em Confirmar em até 5 s (ou espere para desistir).",
                    crate::compartilhado::texto::plural(self.data.eventos.len(), "alerta", "alertas")
                ),
            );
            return;
        }
        if cedo_demais(self.data.apagar_desde) {
            return;
        }
        self.data.apagar_alertas_pendente = 0;
        self.btnApagarAlertas.set_text(ui, "Apagar tudo");
        if let Ok(pasta) = eventos::pasta() {
            let _ = eventos::limpar_com(&pasta, i64::MAX / 2, 0, 0);
        }
        self.mostrar_eventos(ui);
    }
}

// A data e a hora locais do evento, "24/12 21:43"
fn hora(quando: i64) -> String {
    use chrono::TimeZone;
    chrono::Local
        .timestamp_opt(quando, 0)
        .single()
        .map_or_else(String::new, |d| d.format("%d/%m %H:%M").to_string())
}
// #endregion

// #region Foto e qualidade
impl FrmRtsp {
    // Guarda o quadro que está na tela como a foto (JPEG); Salvar foto… grava
    pub(super) fn foto_do_video(&mut self, ui: &mut Ui) -> Result<(), String> {
        let q = quadros::ultimo(0).ok_or(
            "Ainda não chegou nenhum quadro do vídeo: espere a imagem aparecer e tente de novo.",
        )?;
        let imagem = ::image::RgbaImage::from_raw(q.largura, q.altura, q.rgba)
            .ok_or("O quadro do vídeo veio com o tamanho errado.")?;
        let jpeg = eventos::jpeg(&::image::DynamicImage::ImageRgba8(imagem).to_rgb8(), 92)?;
        let tamanho = crate::modulos::http::exibicao::tamanho(jpeg.len());
        self.data.foto = jpeg;
        self.btnSalvarFoto.set_enabled(ui, true);
        self.memDiagnostico.set_text(
            ui,
            format!(
                "✔ Foto do vídeo: {}×{} ({tamanho}). Clique em Salvar foto… para escolher onde gravar.",
                q.largura, q.altura
            ),
        );
        self.tabLateral.set_tab_index(ui, 0);
        Ok(())
    }
}

// O mesmo endereço na outra qualidade: /onvif1 (principal) ↔ /onvif2 (leve)
pub(super) fn trocar_qualidade(url: &str, leve: bool) -> Option<String> {
    let (de, para) = if leve { ("/onvif1", "/onvif2") } else { ("/onvif2", "/onvif1") };
    let corpo = url.trim_end_matches('/');
    corpo
        .strip_suffix(de)
        .map(|base| format!("{base}{para}"))
        .or_else(|| corpo.ends_with(para).then(|| corpo.to_string()))
}

// A qualidade que o endereço já diz (Some(true): leve)
pub(super) fn qualidade_do_endereco(url: &str) -> Option<bool> {
    let corpo = url.trim_end_matches('/');
    if corpo.ends_with("/onvif2") {
        Some(true)
    } else if corpo.ends_with("/onvif1") {
        Some(false)
    } else {
        None
    }
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    // /onvif1 ↔ /onvif2; endereço sem nenhum dos dois não troca
    #[test]
    fn troca_a_qualidade() {
        let u = "rtsp://192.168.1.51:554/onvif1";
        assert_eq!(trocar_qualidade(u, true).as_deref(), Some("rtsp://192.168.1.51:554/onvif2"));
        assert_eq!(trocar_qualidade(u, false).as_deref(), Some(u));
        assert_eq!(qualidade_do_endereco("rtsp://h/onvif2/"), Some(true));
        assert_eq!(trocar_qualidade("rtsp://h/live", true), None);
        assert_eq!(qualidade_do_endereco("rtsp://h/live"), None);
    }

    // O status diz análises/s, ms, lentes, CPU e os quadros/s sem análise, em pt-BR
    #[test]
    fn status_da_deteccao() {
        let r = trabalhador::Resultado {
            numero: 9,
            largura: 1920,
            altura: 2160,
            ms: 71.6,
            fps: 6.14,
            descartados: 3,
            ..Default::default()
        };
        assert_eq!(
            status(&r, 18.2, 7.6),
            "✔ 0 objetos · 6 análises/s · 70 ms por quadro (2 lentes) · CPU do app ~20% da máquina · 8 quadros/s do vídeo sem análise (o modelo analisa até 8 por segundo)"
        );
        // Números perto viram o mesmo texto (o cache de textos acerta)
        let r2 = trabalhador::Resultado { ms: 69.1, fps: 6.12, ..r.clone() };
        assert_eq!(status(&r, 18.2, 7.6), status(&r2, 17.9, 8.4));
    }
}
// #endregion
