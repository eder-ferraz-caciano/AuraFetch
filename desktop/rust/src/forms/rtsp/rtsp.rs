//! Tela do RTSP: testa a câmera (conexão, autenticação e codecs), mostra ao vivo (o
//! VideoPlayer abre o rtsp:// direto, sem ffmpeg), guarda câmeras sem a senha e move o PTZ.

use aylis::prelude::handles::Handle;
#[allow(unused_imports)]
use aylis::prelude::*;

use crate::compartilhado::estados::{self, Estado};
use crate::compartilhado::teclas;

use crate::generated::{Button, FrmRtsp};
use crate::modulos::rtsp::endereco::{self, Endereco};
use crate::modulos::rtsp::onvif::{self, Camera};
use crate::modulos::rtsp::ponte::Ponte;
use crate::modulos::rtsp::ptz::{self, Capacidade};
use crate::modulos::rtsp::{chaveiro, http, salvas, sonda, vigia, zoom};

#[path = "sobreposicao.rs"]
mod sobreposicao;
#[path = "tela_deteccao.rs"]
mod tela_deteccao;


/// Segundos sem quadro novo (com o vídeo já confirmado) para tratar a imagem como parada.
const QUADRO_PARADO_SEGUNDOS: f32 = 10.0;

// #region Estado
/// As câmeras salvas e se o vídeo está aberto.
#[derive(Default)]
pub struct Data {
    salvas: Vec<String>,
    ao_vivo: bool,
    /// O vídeo ao vivo já mandou a primeira imagem (senão o prazo encerra).
    pronto: bool,
    /// Um aviso para o endereço posto no campo pela lista (o change do campo vem depois
    /// e reescreve o diagnóstico: o aviso vai junto).
    aviso: Option<(String, String)>,
    /// A última foto capturada pelo HTTP (para salvar).
    foto: Vec<u8>,
    /// A câmera salva esperando o segundo clique (Confirmar) do Remover.
    remover_pendente: Option<String>,
    /// O número do pedido de remover, para o prazo não desfazer um novo.
    remover_pedido: u64,
    /// Quando o Remover pediu a confirmação: um duplo clique não confirma.
    remover_desde: Option<std::time::Instant>,
    /// Quando um Apagar (zonas ou alertas) pediu a confirmação: um duplo clique não confirma.
    pub(super) apagar_desde: Option<std::time::Instant>,
    /// O endereço de antes de trocar a qualidade: se a nova não abrir, o vídeo volta para ele.
    qualidade_anterior: Option<String>,
    /// O aviso que acompanha o próximo "✔ Ao vivo" (a qualidade que não existe).
    aviso_ao_vivo: Option<String>,
    /// O item do combo que o código pôs (o change dele não é escolha do usuário).
    combo_indice: i64,
    /// A câmera do vídeo aberto (ou abrindo): o campo pode já ter outro endereço.
    no_ar: Option<Endereco>,
    /// A contagem de quadros no último tique do vigia e desde quando ela não muda.
    quadros_vistos: (u64, Option<std::time::Instant>),
    /// O primeiro clique em Apagar (zonas) ou Apagar tudo (alertas): o segundo confirma em
    /// até 5 s. O número identifica o pedido (0: nenhum), para o prazo não desfazer um novo.
    pub(super) apagar_zonas_pendente: u64,
    pub(super) apagar_alertas_pendente: u64,
    pub(super) pedidos: u64,
    /// O PTZ que a câmera mostrou (setas só com ONVIF).
    ptz: Capacidade,
    /// O host cujo PTZ já foi conferido (não confere de novo a cada Ver ao vivo).
    ptz_host: Option<String>,
    /// O vídeo pela ponte já ganhou o segundo prazo para a primeira imagem.
    prazo_extra: bool,
    /// A ponte local do caminho sem DESCRIBE, enquanto o vídeo dela está aberto.
    ponte: Option<crate::modulos::rtsp::ponte::Ponte>,
    /// Cada Ver ao vivo (e cada Parar) é uma geração nova: o resultado em segundo plano de
    /// uma geração antiga é descartado.
    geracao: u64,
    /// O vigia da posição do player (o "✔ Ao vivo" só aparece com o vídeo andando).
    vigia: vigia::Vigia,
    /// A ação que vale no diagnóstico: o resultado de uma ação antiga não escreve por cima.
    vez: Vez,
    /// O Ver ao vivo está conectando (o botão já é Parar e cancela).
    conectando: bool,
    /// A seta que começou o movimento (só ela, ao soltar, manda parar).
    seta_apertada: Option<ComponentId>,
    /// A fase do Ver ao vivo à vista (conectando, abrindo): o tempo corre na tela.
    fase: Option<Fase>,
    /// O desenho por cima do vídeo (caixas e zonas), lido pela pintura do player.
    sobreposicao: std::sync::Arc<std::sync::Mutex<sobreposicao::Sobreposicao>>,
    /// A detecção rodando (None: desligada).
    deteccao: Option<crate::modulos::deteccao::trabalhador::Trabalhador>,
    /// Cada liga/desliga é uma geração: o modelo que termina de abrir depois não vale.
    geracao_deteccao: u64,
    /// O modelo está abrindo em segundo plano.
    abrindo_modelo: bool,
    /// O modelo já aberto de uma vez anterior (desligar guarda; ligar reaproveita).
    pub(super) motor_guardado: Option<Box<dyn crate::modulos::deteccao::motor::Inferir>>,
    /// O último quadro cujas caixas já passaram pelo vigia dos alertas.
    ultimo_analisado: u64,
    /// Quando o status da detecção foi escrito e quantos quadros tinham sido pulados até
    /// ali: o status sai uma vez por segundo, com os pulados por segundo.
    status_escrito: Option<(std::time::Instant, u64)>,
    vigia_alertas: crate::modulos::deteccao::alertas::Vigia,
    /// O relógio dos alertas (o intervalo entre avisos da mesma zona).
    relogio: Relogio,
    cpu: Option<crate::modulos::deteccao::cpu::Medidor>,
    /// O histórico mostrado na lista (o mais novo primeiro).
    eventos: Vec<crate::modulos::deteccao::eventos::Evento>,
}

/// Uma fase do Ver ao vivo com o relógio: o texto base, desde quando e o prazo (se houver).
pub struct Fase {
    base: String,
    inicio: std::time::Instant,
    prazo: Option<u64>,
    vez: u64,
}

/// O contador das ações do usuário, compartilhado com as threads: cada ação pega um número
/// novo, e o resultado em segundo plano só escreve se o número dele ainda é o atual.
#[derive(Clone, Default)]
pub struct Vez(std::sync::Arc<std::sync::atomic::AtomicU64>);

impl Vez {
    // Uma ação nova: as anteriores deixam de valer
    pub fn nova(&self) -> u64 {
        self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1
    }

    // A ação `numero` ainda é a última?
    pub fn atual(&self, numero: u64) -> bool {
        self.0.load(std::sync::atomic::Ordering::SeqCst) == numero
    }
}

/// Um `Instant` com padrão (o `Data` é `Default`).
pub struct Relogio(std::time::Instant);

impl Default for Relogio {
    // Começa a contar agora
    fn default() -> Self {
        Self(std::time::Instant::now())
    }
}

impl Relogio {
    // O tempo desde o começo
    fn elapsed(&self) -> std::time::Duration {
        self.0.elapsed()
    }
}

const CHAVE_SALVAS: &str = "salvas";
/// O prazo (s) da primeira imagem; é o intervalo do tmrAoVivo.
const PRAZO_PRIMEIRA_IMAGEM: u64 = 15;
/// O Confirmar (do Remover e do Apagar) só vale depois deste tempo.
const CONFIRMAR_DEPOIS_MS: u128 = 500;
/// Quantas vezes o vigia reconecta um vídeo que parou antes de desistir.
const RECONEXOES: u32 = 3;
// #endregion

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmRtsp {
    // #region Abertura
    // Carrega as câmeras salvas
    pub fn frmRtsp_show(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Form,
    ) -> Result<(), String> {
        let texto = self.stoCameras.read(ui, CHAVE_SALVAS, "")?;
        self.data.salvas = salvas::ler_lista(&texto);
        self.data.combo_indice = -1;
        if texto.lines().any(|l| l != endereco::esconder_url(l)) {
            // A lista de uma versão antiga tinha a senha no caminho: regrava sem ela
            self.gravar_salvas(ui)?;
        }
        self.atualizar_salvas(ui);
        self.enquadrar(ui);
        self.preparar_deteccao(ui);
        Ok(())
    }

    // Mostra o endereço separado em partes enquanto o usuário digita
    pub fn edtUrl_change(&mut self, ui: &mut Ui, _sender: crate::generated::Edit, value: String) {
        // Outra câmera: o PTZ conferido era da anterior
        let host = endereco::ler(&value).ok().map(|e| e.host);
        if self.data.ptz_host.is_some() && host != self.data.ptz_host {
            self.data.ptz_host = None;
            self.aplicar_ptz(ui, Capacidade::Desconhecida);
        }
        let aviso = match self.data.aviso.take() {
            Some((url, aviso)) if url == value => format!("{aviso}\n\n"),
            _ => String::new(),
        };
        let texto = match endereco::ler(&value) {
            Ok(e) => format!(
                "Host: {}\nPorta: {}\nUsuário: {}\nCaminho: {}\n",
                crate::compartilhado::texto::valor(&e.host),
                e.porta,
                crate::compartilhado::texto::valor(vazio(&e.usuario)),
                crate::compartilhado::texto::valor(&endereco::esconder(&e.caminho))
            ),
            Err(_) if value.trim().is_empty() => String::new(),
            Err(erro) => erro,
        };
        self.memDiagnostico.set_text(ui, format!("{aviso}{texto}"));
        // A lista acompanha o campo (nenhuma marcada quando o endereço não é de uma salva)
        self.marcar_salva(ui);
        // A qualidade acompanha o endereço; as zonas são as desta câmera
        if let Some(leve) = tela_deteccao::qualidade_do_endereco(&value) {
            self.cmbQualidade.set_item_index(ui, i64::from(leve));
        }
        self.carregar_zonas(ui);
    }

    // Enter no endereço: Testar
    pub fn edtUrl_keyDown(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Edit,
        value: aylis::prelude::KeyEvent,
    ) {
        teclas::enter_clica(ui, &value, self.btnTestar.id());
    }
    // #endregion

    // #region Teste e vídeo
    // Testa a câmera em segundo plano (OPTIONS + DESCRIBE)
    pub fn btnTestar_click(&mut self, ui: &mut Ui, _sender: Button) {
        let Some(endereco) = self.endereco_ou_aviso(ui) else {
            return;
        };
        self.memDiagnostico
            .set_text(ui, format!("Testando {}…", endereco.legivel()));
        // O resultado sai no Diagnóstico: a aba dele já vem para a frente
        self.tabLateral.set_tab_index(ui, 0);
        let (memo, aba) = (self.memDiagnostico, self.tabLateral);
        let (dono, botao) = (self.form.id(), self.btnTestar);
        let foco = teclas::ocupar(ui, dono, botao.id(), memo.id());
        let (vez, minha) = (self.data.vez.clone(), self.data.vez.nova());
        let mascarado = endereco.legivel();
        ui.background(
            self.form.id(),
            move || {
                let resultado = sonda::testar(&endereco);
                // DESCRIBE sem 2xx: pergunta ao ONVIF a URL certa (e se ele aceita a senha)
                let falhou = !matches!(&resultado, Ok(d) if (200..300).contains(&d.codigo_describe));
                let onvif = (falhou && !endereco.usuario.is_empty())
                    .then(|| sonda::onvif_da_camera(&endereco));
                // 400 depois da senha: tenta o caminho sem DESCRIBE (OPTIONS → SETUP track1
                // em TCP → PLAY), na URL do ONVIF quando ele deu uma
                // 404: o caminho não existe, e insistir nele só daria outro motivo
                let sem_caminho = matches!(&resultado, Ok(d) if d.codigo_describe == 404)
                    && !onvif.as_ref().is_some_and(|(_, _, uri)| uri.is_some());
                let curto = (falhou && !sem_caminho).then(|| {
                        let alvo = onvif
                            .as_ref()
                            .and_then(|(_, _, uri)| uri.as_deref())
                            .and_then(|uri| crate::modulos::rtsp::endereco::ler(uri).ok())
                            .map(|mut e| {
                                e.usuario = endereco.usuario.clone();
                                e.senha = endereco.senha.clone();
                                e
                            })
                            .unwrap_or_else(|| endereco.clone());
                        crate::modulos::rtsp::ponte::testar_sem_describe(&alvo)
                    });
                (resultado, onvif.map(|(r, t, _)| (r, t)), curto)
            },
            move |ui, (resultado, onvif, curto)| {
                teclas::liberar(ui, dono, botao.id(), memo.id(), foco);
                // Outra ação depois deste Testar: o resultado dele não escreve por cima
                if !vez.atual(minha) {
                    return;
                }
                let respondeu = onvif.as_ref().is_some_and(|(r, _)| *r);
                let mut texto = match resultado {
                    Ok(diagnostico) => {
                        let (icone, frase) = match &curto {
                            Some(Ok(_)) => (
                                "✔",
                                "O vídeo funciona pelo caminho sem DESCRIBE (o firmware recusa o \
                                 DESCRIBE com senha): Ver ao vivo usa esse caminho sozinho."
                                    .to_string(),
                            ),
                            _ => sonda::veredito(&diagnostico, respondeu),
                        };
                        format!("{icone} {mascarado}\n{frase}\n\n{}", sonda::descrever(&diagnostico))
                    }
                    Err(erro) => match &curto {
                        Some(Ok(_)) => format!(
                            "✔ {mascarado}\nO vídeo funciona pelo caminho sem DESCRIBE, que não pede \
                             senha. Ver ao vivo usa esse caminho sozinho.\n\nO caminho padrão \
                             respondeu: {}\n",
                            erro.trim_end_matches('.')
                        ),
                        _ => format!("✖ {mascarado}\n\n{erro}"),
                    },
                };
                if let Some((_, onvif)) = onvif {
                    texto.push_str(&format!("\nONVIF:\n  {onvif}\n"));
                }
                match curto {
                    Some(Ok(ok)) => texto.push_str(&format!("\nCaminho sem DESCRIBE:\n  ✔ {ok}\n")),
                    Some(Err(erro)) => texto.push_str(&format!("\nCaminho sem DESCRIBE:\n  ✖ {erro}\n")),
                    None => {}
                }
                memo.set_text(ui, texto);
                // O resultado fica no Diagnóstico: a aba dele vem para a frente
                aba.set_tab_index(ui, 0);
            },
        );
    }

    // Abre ou fecha o vídeo ao vivo
    pub fn btnAoVivo_click(&mut self, ui: &mut Ui, _sender: Button) -> Result<(), String> {
        if self.data.ao_vivo || self.data.conectando {
            self.parar_video(ui);
            self.memDiagnostico.set_text(ui, "Vídeo parado.");
            return Ok(());
        }
        let Some(endereco) = self.endereco_ou_aviso(ui) else {
            return Ok(());
        };
        // Clique do usuário começa a contagem de reconexões do zero (a reconexão automática
        // passa por aqui e grava a tentativa dela depois)
        self.data.vigia.reconexoes = 0;
        self.data.qualidade_anterior = None;
        self.data.aviso_ao_vivo = None;
        self.abrir_camera(ui, endereco);
        Ok(())
    }

    // Conecta na câmera em segundo plano e abre o vídeo
    fn abrir_camera(&mut self, ui: &mut Ui, endereco: Endereco) {
        self.data.no_ar = Some(endereco.clone());
        self.carregar_zonas(ui);
        // Antes do player, vê se a porta responde: recusada, o erro fica no diagnóstico
        let (host, porta, mascarado) = (endereco.host.clone(), endereco.porta, endereco.legivel());
        let url = endereco.completo();
        let dono = self.form.id();
        // Conectando, o botão já é Parar: cancelar não espera a sonda
        self.data.conectando = true;
        self.btnAoVivo.set_text(ui, "Parar");
        self.comecar_fase(ui, format!("Conectando a {mascarado}…"), None);
        self.data.geracao += 1;
        let geracao = self.data.geracao;
        ui.background(
            dono,
            move || -> Result<(String, Option<Ponte>, u16), String> {
                crate::modulos::rede::ping::testar_porta(&host, porta)?;
                // Firmware que recusa o DESCRIBE com senha (400): o player passa pela ponte
                // local, que abre a câmera pulando o DESCRIBE
                // DESCRIBE sem 2xx (400 do firmware, ou 401 sem senha): o player vai pela
                // ponte, que abre a câmera pulando o DESCRIBE
                match sonda::testar(&endereco) {
                    Ok(d) if (200..300).contains(&d.codigo_describe) => {
                        // H.265: pela ponte, que emenda os quadros perdidos (tela cinza). Se
                        // a câmera não servir por TCP, o player vai direto, como sempre
                        if !d.midias.iter().any(|m| m.to_ascii_uppercase().starts_with("VIDEO H265")) {
                            return Ok((url, None, d.codigo_describe));
                        }
                        match Ponte::iniciar_padrao(endereco.clone()) {
                            Ok(ponte) => Ok((ponte.url.clone(), Some(ponte), d.codigo_describe)),
                            Err(erro) => {
                                eprintln!("aurafetch[ponte] sem a emenda do H.265 ({erro}); player direto na câmera");
                                Ok((url, None, d.codigo_describe))
                            }
                        }
                    }
                    // O caminho não existe: a ponte não resolveria, e o player só daria o
                    // prazo esgotado sem dizer por quê
                    Ok(d) if d.codigo_describe == 404 => Err(format!(
                        "A câmera respondeu 404: o caminho \"{}\" não existe nela.\nConfira o caminho (ex.: /stream1, /onvif1) ou use Testar para ver o que ela responde.",
                        endereco::esconder(&endereco.caminho)
                    )),
                    // Sem pré-teste: uma sessão a mais deixaria a câmera ocupada para a ponte
                    outro => {
                        let codigo = outro.map_or(0, |d| d.codigo_describe);
                        let ponte = Ponte::iniciar(endereco.clone())?;
                        Ok((ponte.url.clone(), Some(ponte), codigo))
                    }
                }
            },
            move |ui, resultado| {
                ui.with_form::<FrmRtsp>(dono, move |form, ui| {
                    // Parado (ou outro Ver ao vivo) antes do resultado: este não abre nada
                    if form.data.geracao != geracao {
                        return;
                    }
                    form.data.conectando = false;
                    match resultado {
                        Ok((url, ponte, codigo)) => {
                            let com_senha = form.camera_da_tela(ui).is_ok_and(|e| !e.senha.is_empty());
                            let caminho = match (ponte.as_ref().is_some_and(|p| p.sem_describe), com_senha) {
                                (true, _) if codigo == 401 => " pelo caminho sem DESCRIBE (a câmera respondeu 401 no caminho padrão)",
                                (true, true) => " pelo caminho sem DESCRIBE (o firmware recusa o DESCRIBE com senha)",
                                (true, false) => " pelo caminho sem DESCRIBE (a câmera não aceitou o DESCRIBE)",
                                _ => "",
                            };
                            form.comecar_fase(
                                ui,
                                format!("Abrindo o vídeo de {mascarado}{caminho}…"),
                                Some(PRAZO_PRIMEIRA_IMAGEM),
                            );
                            form.data.ponte = ponte;
                            form.tocar(ui, &url);
                        }
                        Err(erro) => {
                            if form.voltar_qualidade(ui) {
                                return;
                            }
                            form.encerrar_fase(ui);
                            form.data.no_ar = None;
                            form.carregar_zonas(ui);
                            form.btnAoVivo.set_text(ui, "Ver ao vivo");
                            // O motivo fica no Diagnóstico: a aba dele vem para a frente
                            form.tabLateral.set_tab_index(ui, 0);
                            form.memDiagnostico
                                .set_text(ui, format!("✖ {mascarado}\n\n{erro}"));
                            form.mostrar_video(ui, false);
                        }
                    }
                });
            },
        );
    }

    // A cada meio segundo: o tempo da fase (e a tentativa da ponte) no diagnóstico
    pub fn tmrProgresso_timer(&mut self, ui: &mut Ui, _sender: crate::generated::Timer) {
        let Some(fase) = &self.data.fase else {
            self.tmrProgresso.set_enabled(ui, false);
            return;
        };
        // Outra ação escreveu no diagnóstico: o relógio para
        if !self.data.vez.atual(fase.vez) {
            self.data.fase = None;
            self.tmrProgresso.set_enabled(ui, false);
            return;
        }
        // A ponte já sabe que não abre: diz o motivo sem esperar o prazo
        if let Some(erro) = self.data.ponte.as_ref().and_then(Ponte::falha) {
            self.falha_da_ponte(ui, &erro);
            return;
        }
        let tentativa = crate::modulos::rtsp::ponte::TENTATIVA
            .load(std::sync::atomic::Ordering::SeqCst);
        let texto = texto_da_fase(
            &fase.base,
            fase.inicio.elapsed().as_secs(),
            fase.prazo,
            tentativa,
        );
        self.memDiagnostico.set_text(ui, texto);
    }

    // A ponte não abriu a câmera: fecha e mostra o motivo que ela deu
    fn falha_da_ponte(&mut self, ui: &mut Ui, erro: &str) {
        if self.voltar_qualidade(ui) {
            return;
        }
        let falta_senha = self.camera_da_tela(ui).is_ok_and(|e| e.senha.is_empty());
        let dica = match (erro.contains("401"), falta_senha) {
            (true, true) => "\nEscreva o usuário e a senha no endereço: rtsp://usuário:senha@host/caminho.",
            (true, false) => "\nConfira o usuário e a senha no endereço.",
            _ => "",
        };
        self.parar_video(ui);
        self.memDiagnostico
            .set_text(ui, format!("✖ O vídeo não abriu.\n\n{erro}{dica}"));
        self.tabLateral.set_tab_index(ui, 0);
    }

    // A qualidade escolhida não abriu: volta para a anterior, que funcionava
    fn voltar_qualidade(&mut self, ui: &mut Ui) -> bool {
        let Some(anterior) = self.data.qualidade_anterior.take() else {
            return false;
        };
        let Ok(camera) = endereco::ler(&anterior) else {
            return false;
        };
        // Outro endereço digitado nesse meio-tempo fica como está
        let da_troca = |url: &str| {
            let leve = tela_deteccao::qualidade_do_endereco(&anterior) == Some(true);
            tela_deteccao::trocar_qualidade(url, leve).as_deref() == Some(anterior.trim_end_matches('/'))
        };
        if da_troca(&self.edtUrl.text(ui)) {
            self.edtUrl.set_text(ui, anterior.clone());
        }
        self.parar_video(ui);
        self.data.aviso_ao_vivo = Some(
            "⚠ A câmera não abriu a outra qualidade: o vídeo voltou para a anterior.".into(),
        );
        self.abrir_camera(ui, camera);
        true
    }

    // Começa uma fase com relógio (o texto base já fica no diagnóstico)
    fn comecar_fase(&mut self, ui: &mut Ui, base: String, prazo: Option<u64>) {
        self.memDiagnostico.set_text(ui, base.clone());
        self.data.fase = Some(Fase {
            base,
            inicio: std::time::Instant::now(),
            prazo,
            vez: self.data.vez.nova(),
        });
        self.tmrProgresso.set_enabled(ui, true);
    }

    // Para o relógio da fase
    fn encerrar_fase(&mut self, ui: &mut Ui) {
        self.data.fase = None;
        self.tmrProgresso.set_enabled(ui, false);
    }

    // O vídeo abriu
    pub fn vidCamera_ready(&mut self, ui: &mut Ui, _sender: crate::generated::VideoPlayer) {
        // Um "pronto" atrasado de um vídeo já parado não vale
        if !self.data.ao_vivo {
            return;
        }
        self.data.pronto = true;
        self.encerrar_fase(ui);
        self.tmrAoVivo.set_enabled(ui, false);
        // O ✔ espera o vigia ver o vídeo andar
        let posicao = self.vidCamera.position(ui);
        self.data.vigia.comecar(posicao);
        self.tmrVigia.set_enabled(ui, true);
        self.memDiagnostico
            .set_text(ui, "Primeira imagem recebida; conferindo se o vídeo anda…");
    }

    // A cada segundo: confirma o vídeo andando, ou reconecta o que parou
    pub fn tmrVigia_timer(&mut self, ui: &mut Ui, _sender: crate::generated::Timer) {
        if !self.data.ao_vivo {
            self.tmrVigia.set_enabled(ui, false);
            return;
        }
        let posicao = self.vidCamera.position(ui);
        let tocando = self.vidCamera.playing(ui);
        // O relógio do player pode seguir com a imagem congelada (o QA viu 7 min assim):
        // sem quadro novo por QUADRO_PARADO_SEGUNDOS com o vídeo já confirmado, reconecta
        let contagem = crate::modulos::rtsp::quadros::contagem();
        if contagem != self.data.quadros_vistos.0 {
            self.data.quadros_vistos = (contagem, Some(std::time::Instant::now()));
        } else if self.data.pronto
            && self.data.quadros_vistos.1.is_some_and(|t| t.elapsed().as_secs_f32() > QUADRO_PARADO_SEGUNDOS)
        {
            self.data.quadros_vistos.1 = None;
            self.reconectar(ui);
            return;
        }
        match self.data.vigia.observar(posicao, tocando) {
            vigia::Veredito::Esperando => {}
            vigia::Veredito::Andando => self.confirmar_ao_vivo(ui),
            vigia::Veredito::Parou => self.reconectar(ui),
        }
    }

    // O vídeo andou: agora sim, "✔ Ao vivo" com o caminho usado
    fn confirmar_ao_vivo(&mut self, ui: &mut Ui) {
        self.data.qualidade_anterior = None;
        self.medir_video();
        self.enquadrar(ui);
        let aviso = self.data.aviso_ao_vivo.take().map_or_else(String::new, |a| format!("{a}\n\n"));
        self.tabDiagnostico.set_caption(ui, "Diag.");
        self.conferir_ptz(ui);
        self.btnFotoVideo.set_enabled(ui, true);
        if let Ok(e) = self.camera_da_tela(ui) {
            // Diz o caminho: o padrão (com DESCRIBE) ou a ponte local sem DESCRIBE
            let caminho = if self.data.ponte.as_ref().is_some_and(|p| p.sem_describe) {
                "\n\nCaminho: sem DESCRIBE, pela ponte local (OPTIONS → SETUP track1 em TCP → \
                 PLAY). O firmware desta câmera recusa o DESCRIBE com senha; esse caminho não \
                 precisa dela."
            } else if self.data.ponte.is_some() {
                "\n\nCaminho: padrão (DESCRIBE → SETUP → PLAY), pela ponte local, que emenda os \
                 quadros H.265 perdidos."
            } else {
                "\n\nCaminho: padrão (DESCRIBE → SETUP → PLAY)."
            };
            let reconectado = match self.data.vigia.reconexoes {
                0 => String::new(),
                n => format!("\n\nReconectado depois de o vídeo parar ({n}×)."),
            };
            self.memDiagnostico.set_text(
                ui,
                format!("{aviso}✔ Ao vivo: {}{caminho}{reconectado}", e.legivel()),
            );
        }
    }

    // O player parou de andar: fecha e abre de novo (até RECONEXOES vezes) e avisa
    fn reconectar(&mut self, ui: &mut Ui) {
        let tentativa = self.data.vigia.reconexoes + 1;
        // A câmera que estava no ar, mesmo com outro endereço já digitado no campo
        let camera = self.camera_da_tela(ui);
        self.parar_video(ui);
        if tentativa > RECONEXOES {
            self.memDiagnostico.set_text(
                ui,
                format!("✖ O vídeo parou e não voltou depois de {RECONEXOES} reconexões.\nA câmera pode estar ocupada com outro aplicativo; feche-o e clique em Ver ao vivo."),
            );
            return;
        }
        self.memDiagnostico.set_text(
            ui,
            format!("↻ O vídeo parou; reconectando ({tentativa}/{RECONEXOES})…"),
        );
        if let Ok(camera) = camera {
            self.abrir_camera(ui, camera);
        }
        self.data.vigia.reconexoes = tentativa;
    }

    // O vídeo não mandou imagem no prazo: encerra e diz o porquê
    pub fn tmrAoVivo_timer(&mut self, ui: &mut Ui, _sender: crate::generated::Timer) {
        self.tmrAoVivo.set_enabled(ui, false);
        if self.data.ao_vivo && !self.data.pronto {
            // Pela ponte, a primeira imagem espera o quadro-chave da câmera: dá mais um prazo
            if self.data.ponte.is_some() && !self.data.prazo_extra {
                self.data.prazo_extra = true;
                self.tmrAoVivo.set_enabled(ui, true);
                self.comecar_fase(
                    ui,
                    "Conectado, esperando o quadro-chave da câmera…".into(),
                    Some(PRAZO_PRIMEIRA_IMAGEM),
                );
                return;
            }
            if self.voltar_qualidade(ui) {
                return;
            }
            let tentativa = self.data.vigia.reconexoes;
            let camera = self.camera_da_tela(ui);
            self.parar_video(ui);
            self.data.vigia.reconexoes = tentativa;
            // Só fala de senha quando o endereço tem uma
            let confira = if camera.is_ok_and(|e| !e.senha.is_empty()) {
                "o caminho (ex.: /stream1) e a senha"
            } else {
                "o caminho (ex.: /stream1)"
            };
            self.memDiagnostico.set_text(
                ui,
                format!("✖ O vídeo não começou no prazo: a câmera aceitou a conexão, mas não mandou imagem.\nConfira {confira}, ou use Testar para ver o que ela responde."),
            );
            self.tabLateral.set_tab_index(ui, 0);
        }
    }

    // O vídeo falhou: fecha e mostra o motivo
    pub fn vidCamera_error(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::VideoPlayer,
        value: String,
    ) {
        // O erro atrasado de um vídeo já parado não interessa (e pararia o próximo)
        if !self.data.ao_vivo {
            return;
        }
        // A ponte sabe o motivo; o GStreamer só diria "Unhandled error"
        if let Some(erro) = self.data.ponte.as_ref().and_then(Ponte::falha) {
            self.falha_da_ponte(ui, &erro);
            return;
        }
        if !self.data.pronto && self.voltar_qualidade(ui) {
            return;
        }
        let camera = self.camera_da_tela(ui);
        self.parar_video(ui);
        // A mensagem do player pode trazer o endereço: a senha não aparece
        let mensagem = match camera {
            Ok(e) => {
                let mut texto = value.replace(&e.caminho, &endereco::esconder(&e.caminho));
                if !e.senha.is_empty() {
                    texto = texto
                        .replace(&e.credenciais(true), &e.credenciais(false))
                        .replace(&e.senha, "***");
                }
                texto
            }
            Err(_) => value,
        };
        // Falta de GStreamer/decodificador: diz o que instalar, com o erro cru embaixo
        let texto = match crate::modulos::rtsp::decodificador::explicar(&mensagem) {
            Some(explicacao) => format!("✖ {explicacao}\n\nDetalhe: {mensagem}"),
            None => format!("✖ O vídeo não abriu:\n{mensagem}\n\nUse Testar para ver o que a câmera responde."),
        };
        self.memDiagnostico.set_text(ui, texto);
        self.tabLateral.set_tab_index(ui, 0);
    }

    // Liga e desliga o som da câmera
    pub fn chkSom_change(&mut self, ui: &mut Ui, _sender: crate::generated::CheckBox, value: bool) {
        self.vidCamera.set_muted(ui, !value);
    }
    // #endregion

    // #region Câmeras salvas
    // Escolher uma salva põe o endereço no campo, com a senha do chaveiro quando lembrada;
    // sem ela, avisa para digitá-la (senão a câmera recusa)
    pub fn cmbSalvas_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::ComboBox,
        _value: String,
    ) {
        let indice = self.cmbSalvas.item_index(ui);
        // Marcado pelo código para acompanhar o campo: não é uma escolha
        if indice == self.data.combo_indice {
            return;
        }
        self.data.combo_indice = indice;
        self.desistir_de_remover(ui);
        let Some(salva) = usize::try_from(indice)
            .ok()
            .and_then(|i| self.data.salvas.get(i))
            .cloned()
        else {
            return;
        };
        let Ok(mut endereco) = endereco::ler(&salva) else {
            return;
        };
        let no_caminho = endereco::falta_senha(&endereco.caminho);
        let (url, aviso, lembrada) = if endereco.usuario.is_empty() && !no_caminho {
            (salva, None, false)
        } else {
            match chaveiro::ler(&salva) {
                Ok(Some(guardado)) => {
                    // Com a senha no caminho, o chaveiro guarda o endereço inteiro
                    let completo = if no_caminho {
                        guardado
                    } else {
                        endereco.senha = guardado;
                        endereco.completo()
                    };
                    (
                        completo,
                        Some("🔑 Senha lida do chaveiro do sistema.".to_string()),
                        true,
                    )
                }
                Ok(None) if no_caminho => (
                    salva,
                    Some("⚠ Digite a senha: esta câmera foi salva sem ela. Troque o *** do endereço pela senha antes de Testar ou Ver ao vivo; marque Lembrar senha e Salvar para guardá-la no chaveiro.".to_string()),
                    false,
                ),
                Ok(None) => (
                    salva,
                    Some(format!(
                        "⚠ Digite a senha: esta câmera foi salva sem ela. Escreva-a na URL ({}:SENHA@…) antes de Testar ou Ver ao vivo; marque Lembrar senha e Salvar para guardá-la no chaveiro.",
                        crate::compartilhado::texto::valor(&endereco.usuario)
                    )),
                    false,
                ),
                Err(erro) => (
                    salva,
                    Some(format!("⚠ Digite a senha: não li o chaveiro ({erro})")),
                    false,
                ),
            }
        };
        self.chkLembrarSenha.set_checked(ui, lembrada);
        if let Some(aviso) = aviso {
            self.data.aviso = Some((url.clone(), aviso));
        }
        self.edtUrl.set_text(ui, url);
        self.edtUrl.set_focus(ui);
    }

    // Guarda o endereço atual, sem a senha
    pub fn btnSalvar_click(&mut self, ui: &mut Ui, _sender: Button) -> Result<(), String> {
        let resultado = self.btnSalvar_click_tentar(ui, _sender);
        self.avisar(ui, resultado);
        Ok(())
    }

    // O trabalho do btnSalvar_click (o erro volta para o diagnóstico)
    fn btnSalvar_click_tentar(&mut self, ui: &mut Ui, _sender: Button) -> Result<(), String> {
        let url = self.edtUrl.text(ui);
        let endereco = self.endereco(ui)?;
        let no_caminho = endereco::esconder(&endereco.caminho) != endereco.caminho;
        let sem_senha = endereco.senha.is_empty() && !no_caminho;
        if self.chkLembrarSenha.checked(ui) && endereco::falta_senha(&endereco.caminho) {
            return Err("para lembrar a senha, troque o *** do endereço por ela e salve de novo.".into());
        }
        self.data.salvas = salvas::incluir(&self.data.salvas, &url)?;
        let chave = salvas::sem_senha(&url)?;
        // A senha vai para o chaveiro do sistema só com Lembrar senha; desmarcado, sai de lá
        let situacao = if self.chkLembrarSenha.checked(ui) {
            if sem_senha {
                return Err("para lembrar a senha, escreva-a na URL (rtsp://usuário:senha@…) e salve de novo.".into());
            }
            // Com a senha no caminho, guarda o endereço inteiro
            let segredo = if no_caminho { endereco.completo() } else { endereco.senha.clone() };
            chaveiro::guardar(&chave, &segredo)?;
            "✔ Câmera salva; a senha ficou no chaveiro do sistema."
        } else {
            chaveiro::esquecer(&chave).ok();
            if sem_senha {
                "✔ Câmera salva."
            } else {
                "✔ Câmera salva sem a senha: ao escolhê-la, digite a senha de novo (ou marque Lembrar senha)."
            }
        };
        self.gravar_salvas(ui)?;
        self.memDiagnostico.set_text(ui, situacao);
        Ok(())
    }

    // Tira o endereço escolhido da lista
    pub fn btnRemover_click(&mut self, ui: &mut Ui, _sender: Button) -> Result<(), String> {
        let resultado = self.btnRemover_click_tentar(ui, _sender);
        self.avisar(ui, resultado);
        Ok(())
    }

    // O trabalho do btnRemover_click (o erro volta para o diagnóstico)
    fn btnRemover_click_tentar(&mut self, ui: &mut Ui, _sender: Button) -> Result<(), String> {
        let indice = self.cmbSalvas.item_index(ui);
        let Some(url) = usize::try_from(indice)
            .ok()
            .and_then(|i| self.data.salvas.get(i))
            .cloned()
        else {
            self.memDiagnostico
                .set_text(ui, "Escolha na lista a câmera salva que quer remover.");
            return Ok(());
        };
        let legivel = endereco::ler(&url).map_or(url.clone(), |e| e.legivel());
        // Primeiro clique pede confirmação; o segundo (na mesma câmera) remove
        if self.data.remover_pendente.as_deref() != Some(url.as_str()) {
            self.data.remover_pendente = Some(url);
            self.data.remover_desde = Some(std::time::Instant::now());
            self.btnRemover.set_text(ui, "Confirmar");
            self.data.pedidos += 1;
            let (dono, pedido) = (self.form.id(), self.data.pedidos);
            let pergunta = format!("Remover {legivel} das câmeras salvas (e a senha dela do chaveiro)?\nClique em Confirmar em até 5 segundos para remover.");
            self.memDiagnostico.set_text(ui, pergunta.clone());
            self.data.remover_pedido = pedido;
            // Sem o segundo clique em 5 s, o botão volta: um clique perdido não apaga
            ui.set_timeout(5000, move |ui| {
                ui.with_form::<FrmRtsp>(dono, move |form, ui| {
                    if form.data.remover_pedido == pedido && form.data.remover_pendente.is_some() {
                        form.desistir_de_remover(ui);
                        // A pergunta venceu: não fica na tela pedindo um clique
                        if form.memDiagnostico.text(ui) == pergunta {
                            form.memDiagnostico
                                .set_text(ui, "Nada foi removido: o prazo para confirmar passou.");
                        }
                    }
                });
            });
            return Ok(());
        }
        // Um duplo clique não confirma
        if cedo_demais(self.data.remover_desde) {
            return Ok(());
        }
        self.desistir_de_remover(ui);
        self.data.salvas = salvas::remover(&self.data.salvas, &url);
        chaveiro::esquecer(&url).ok();
        self.gravar_salvas(ui)?;
        self.memDiagnostico
            .set_text(ui, format!("✔ {legivel} removida das câmeras salvas."));
        Ok(())
    }

    // Esquece o Remover pela metade e volta o botão
    fn desistir_de_remover(&mut self, ui: &mut Ui) {
        self.data.remover_pendente = None;
        self.btnRemover.set_text(ui, "Remover");
    }

    // Marca no combo a câmera do campo (ou nenhuma)
    fn marcar_salva(&mut self, ui: &mut Ui) {
        let indice = salvas::posicao(&self.data.salvas, &self.edtUrl.text(ui))
            .map_or(-1, |i| i as i64);
        if self.data.combo_indice != indice || self.cmbSalvas.item_index(ui) != indice {
            self.data.combo_indice = indice;
            self.desistir_de_remover(ui);
            self.cmbSalvas.set_item_index(ui, indice);
        }
    }
    // #endregion

    // #region HTTP
    // Captura uma foto pelo HTTP da câmera, tentando os caminhos conhecidos
    pub fn btnFoto_click(&mut self, ui: &mut Ui, sender: Button) {
        let Some(endereco) = self.endereco_ou_aviso(ui) else {
            return;
        };
        let porta = self.nbxPortaHttp.value(ui) as u16;
        let (memo, imagem, video, salvar) = (
            self.memDiagnostico,
            self.imgFoto,
            self.vidCamera,
            self.btnSalvarFoto,
        );
        let dono = self.form.id();
        memo.set_text(ui, "Procurando a foto pelo HTTP…");
        let foco = teclas::ocupar(ui, dono, sender.id(), memo.id());
        let (vez, minha) = (self.data.vez.clone(), self.data.vez.nova());
        ui.background(
            dono,
            move || http::capturar_foto(&endereco, porta),
            move |ui, (resultado, log)| {
                teclas::liberar(ui, dono, sender.id(), memo.id(), foco);
                if !vez.atual(minha) {
                    return;
                }
                let fim = match resultado {
                    Ok((caminho, bytes)) => {
                        imagem.set_image_bytes(ui, &bytes);
                        imagem.set_visible(ui, true);
                        video.set_visible(ui, false);
                        salvar.set_enabled(ui, true);
                        ui.with_form::<FrmRtsp>(dono, move |form, ui| {
                            form.mostrar_video(ui, true);
                            form.data.foto = bytes;
                        });
                        format!("Foto de {caminho}")
                    }
                    Err(erro) => erro,
                };
                memo.set_text(ui, http::relatorio("Foto pelo HTTP", &log, &fim));
            },
        );
    }

    // Procura o MJPEG pelo HTTP e toca no player
    pub fn btnMjpeg_click(&mut self, ui: &mut Ui, sender: Button) {
        let Some(endereco) = self.endereco_ou_aviso(ui) else {
            return;
        };
        let porta = self.nbxPortaHttp.value(ui) as u16;
        let memo = self.memDiagnostico;
        let dono = self.form.id();
        memo.set_text(ui, "Procurando o MJPEG pelo HTTP…");
        let foco = teclas::ocupar(ui, dono, sender.id(), memo.id());
        let (vez, minha) = (self.data.vez.clone(), self.data.vez.nova());
        let camera = endereco.clone();
        ui.background(
            dono,
            move || http::achar_mjpeg(&endereco, porta),
            move |ui, (resultado, log)| {
                teclas::liberar(ui, dono, sender.id(), memo.id(), foco);
                if !vez.atual(minha) {
                    return;
                }
                let fim = match resultado {
                    Ok(url) => {
                        ui.with_form::<FrmRtsp>(dono, move |form, ui| {
                            form.data.no_ar = Some(camera);
                            form.tocar(ui, &url);
                        });
                        "Tocando o MJPEG".to_string()
                    }
                    Err(erro) => erro,
                };
                memo.set_text(ui, http::relatorio("MJPEG pelo HTTP", &log, &fim));
            },
        );
    }

    // Escolhe onde salvar a foto
    pub fn btnSalvarFoto_click(&mut self, ui: &mut Ui, _sender: Button) {
        self.dlgSalvarFoto.execute(ui);
    }

    // Grava a foto no arquivo escolhido
    pub fn dlgSalvarFoto_select(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::SaveDialog,
        value: Vec<String>,
    ) -> Result<(), String> {
        let Some(destino) = value.first() else {
            return Ok(());
        };
        std::fs::write(destino, &self.data.foto)
            .map_err(|e| format!("Não foi possível gravar {destino}: {e}"))?;
        self.memDiagnostico
            .set_text(ui, format!("Foto salva em {destino}"));
        Ok(())
    }
    // #endregion

    // #region Zoom digital
    // Zoom ou enquadramento mudou: reposiciona o player
    pub fn trkZoom_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::TrackBar,
        _value: f64,
    ) {
        self.enquadrar(ui);
    }

    // A tela mudou de tamanho: em tela estreita, o painel lateral encolhe
    pub fn frmRtsp_resize(&mut self, ui: &mut Ui, _sender: crate::generated::Form) {
        // Tela estreita (abaixo de 900 px): o painel lateral e os botões encolhem, para o
        // combo das câmeras e o vídeo não ficarem espremidos
        let largura = ui
            .absolute_rect(self.form.id())
            .map_or(1000.0, |r| r.width as f64);
        let (lateral, botao) = medidas_estreitas(largura);
        self.pnlLateral.set_width(ui, lateral);
        self.btnSalvar.set_width(ui, botao);
        self.btnRemover.set_width(ui, botao);
    }

    // O quadro mudou de tamanho: reposiciona o player
    pub fn pnlVideo_resize(&mut self, ui: &mut Ui, _sender: crate::generated::Panel) {
        self.enquadrar(ui);
    }

    // Põe o player do tamanho e na posição do zoom
    fn enquadrar(&self, ui: &mut Ui) {
        // Escondido, o quadro não tem o tamanho certo: `tocar` enquadra quando ele aparece
        if !self.pnlVideo.visible(ui) {
            return;
        }
        let e = zoom::enquadrar(
            (self.pnlVideo.width(ui), self.pnlVideo.height(ui)),
            crate::modulos::rtsp::quadros::tamanho(),
            self.trkZoom.value(ui),
            self.trkPanX.value(ui),
            self.trkPanY.value(ui),
        );
        self.vidCamera.set_left(ui, e.esquerda);
        self.vidCamera.set_top(ui, e.topo);
        self.vidCamera.set_width(ui, e.largura);
        self.vidCamera.set_height(ui, e.altura);
    }
    // #endregion

    // #region PTZ
    // Procura a porta do ONVIF nas portas comuns
    pub fn btnDescobrir_click(&mut self, ui: &mut Ui, _sender: Button) -> Result<(), String> {
        let resultado = self.btnDescobrir_click_tentar(ui, _sender);
        self.avisar(ui, resultado);
        Ok(())
    }

    // O trabalho do btnDescobrir_click (o erro volta para o diagnóstico)
    fn btnDescobrir_click_tentar(&mut self, ui: &mut Ui, _sender: Button) -> Result<(), String> {
        let host = self.endereco(ui)?.host;
        // Uma porta digitada que não vale é dita, não ignorada
        let digitada = self.edtPortaOnvif.text(ui);
        let lida = crate::modulos::rede::ping::ler_porta(&digitada);
        let aviso = match &lida {
            Err(erro) if !digitada.trim().is_empty() => {
                // Na aba PTZ também: quem clicou em Procurar está olhando para ela
                self.lblPtzEstado.set_text(ui, format!("⚠ {erro} Procurando nas portas comuns."));
                format!("⚠ {erro} Procurando nas portas comuns.\n")
            }
            _ => String::new(),
        };
        let primeira = lida.as_ref().ok().copied();
        let aviso_ptz = match &lida {
            Err(erro) if !digitada.trim().is_empty() => format!("⚠ {erro}\n"),
            _ => String::new(),
        };
        let (edit, botao, memo) = (self.edtPortaOnvif, self.btnDescobrir, self.memDiagnostico);
        let dono = self.form.id();
        // O campo da porta fica ao lado do botão (o diagnóstico está em outra aba)
        let foco = teclas::ocupar(ui, dono, botao.id(), edit.id());
        let (vez, minha) = (self.data.vez.clone(), self.data.vez.nova());
        memo.set_text(
            ui,
            format!(
                "Procurando o ONVIF em {}…",
                crate::compartilhado::texto::valor(&host)
            ),
        );
        ui.background(
            self.form.id(),
            move || onvif::descobrir_porta(&host, primeira),
            move |ui, (porta, log)| {
                teclas::liberar(ui, dono, botao.id(), edit.id(), foco);
                if !vez.atual(minha) {
                    return;
                }
                let fim = match porta {
                    Some(p) => {
                        edit.set_text(ui, p.to_string());
                        format!("Porta ONVIF: {p}")
                    }
                    None => "Nenhuma porta ONVIF respondeu.".to_string(),
                };
                memo.set_text(
                    ui,
                    format!("{aviso}Descoberta do ONVIF\n{}\n\n{fim}", log.join("\n")),
                );
                let capacidade = porta.map_or(Capacidade::SemOnvif, Capacidade::Onvif);
                ui.with_form::<FrmRtsp>(dono, move |form, ui| {
                    form.aplicar_ptz(ui, capacidade.clone());
                    // Na aba PTZ também: o aviso da porta digitada e qual foi tentada
                    let mut frase = ptz::frase(&capacidade);
                    if let (Capacidade::SemOnvif, Some(p)) = (&capacidade, primeira) {
                        frase = frase.replacen("respondeu (", &format!("respondeu ({p}, "), 1);
                    }
                    form.lblPtzEstado.set_text(ui, format!("{}{frase}", aviso_ptz));
                });
            },
        );
        Ok(())
    }

    // Segurar uma seta: começa a mover
    pub fn btnPtz_pointer_down(
        &mut self,
        ui: &mut Ui,
        sender: Button,
        _value: PointerEvent,
    ) -> Result<(), String> {
        let resultado = self.btnPtz_pointer_down_tentar(ui, sender, _value);
        self.avisar(ui, resultado);
        Ok(())
    }

    // O trabalho do btnPtz_pointer_down (o erro volta para o diagnóstico)
    fn btnPtz_pointer_down_tentar(
        &mut self,
        ui: &mut Ui,
        sender: Button,
        _value: PointerEvent,
    ) -> Result<(), String> {
        // Só a seta à vista, habilitada e com o botão esquerdo move a câmera
        if _value.button != PointerButton::Primary
            || !sender.enabled(ui)
            || !self.grdPtz.visible(ui)
            || !self.grdPtz.enabled(ui)
        {
            return Ok(());
        }
        let Some((x, y)) = self.direcao(sender) else {
            return Ok(());
        };
        self.data.seta_apertada = Some(sender.id());
        self.data.vez.nova();
        let velocidade = self.trkVelocidade.value(ui);
        let camera = self.camera_onvif(ui)?;
        enviar_ptz(ui, self.form.id(), move || {
            onvif::mover(&camera, x * velocidade, y * velocidade)
        });
        Ok(())
    }

    // Soltar a seta: para
    pub fn btnPtz_pointer_up(
        &mut self,
        ui: &mut Ui,
        _sender: Button,
        _value: PointerEvent,
    ) -> Result<(), String> {
        let resultado = self.btnPtz_pointer_up_tentar(ui, _sender, _value);
        self.avisar(ui, resultado);
        Ok(())
    }

    // O trabalho do btnPtz_pointer_up (o erro volta para o diagnóstico)
    fn btnPtz_pointer_up_tentar(
        &mut self,
        ui: &mut Ui,
        _sender: Button,
        _value: PointerEvent,
    ) -> Result<(), String> {
        // Soltar sem ter apertado uma seta (o ponteiro chegou já apertado): nada a parar
        if self.data.seta_apertada.take() != Some(_sender.id()) {
            return Ok(());
        }
        let camera = self.camera_onvif(ui)?;
        enviar_ptz(ui, self.form.id(), move || onvif::parar(&camera));
        Ok(())
    }

    // O botão do meio para o movimento
    pub fn btnPtzParar_click(&mut self, ui: &mut Ui, _sender: Button) -> Result<(), String> {
        let resultado = self.btnPtzParar_click_tentar(ui, _sender);
        self.avisar(ui, resultado);
        Ok(())
    }

    // O trabalho do btnPtzParar_click (o erro volta para o diagnóstico)
    fn btnPtzParar_click_tentar(&mut self, ui: &mut Ui, _sender: Button) -> Result<(), String> {
        if !self.grdPtz.visible(ui) || !self.grdPtz.enabled(ui) {
            return Ok(());
        }
        self.data.seta_apertada = None;
        let camera = self.camera_onvif(ui)?;
        enviar_ptz(ui, self.form.id(), move || onvif::parar(&camera));
        Ok(())
    }
    // #endregion

    // #region Auxiliares
    // Um erro de handler vai para o diagnóstico, à vista (o Err do handler não aparece)
    fn avisar(&self, ui: &mut Ui, resultado: Result<(), String>) {
        if let Err(erro) = resultado {
            self.memDiagnostico.set_text(ui, format!("✖ {erro}"));
        }
    }

    // O endereço do campo, validado
    fn endereco(&self, ui: &Ui) -> Result<Endereco, String> {
        endereco::ler(&self.edtUrl.text(ui))
    }

    // A câmera do vídeo aberto; sem vídeo, a do campo
    pub(super) fn camera_da_tela(&self, ui: &Ui) -> Result<Endereco, String> {
        self.data.no_ar.clone().map_or_else(|| self.endereco(ui), Ok)
    }

    // O endereço do campo, ou o erro escrito no diagnóstico (o handler só para)
    fn endereco_ou_aviso(&self, ui: &mut Ui) -> Option<Endereco> {
        let lido = self.endereco(ui).and_then(|e| {
            if endereco::falta_senha(&e.caminho) {
                return Err("Troque o *** do endereço pela senha da câmera.".into());
            }
            Ok(e)
        });
        match lido {
            Ok(e) => Some(e),
            Err(erro) => {
                self.memDiagnostico.set_text(ui, format!("✖ {erro}"));
                // O motivo está no Diagnóstico: a aba dele vem para a frente
                self.tabLateral.set_tab_index(ui, 0);
                None
            }
        }
    }

    // Mostra o PTZ que a câmera tem: setas só com ONVIF; sem ele, a frase do porquê
    fn aplicar_ptz(&mut self, ui: &mut Ui, capacidade: Capacidade) {
        let ativo = matches!(capacidade, Capacidade::Onvif(_));
        if let Capacidade::Onvif(porta) = capacidade {
            self.edtPortaOnvif.set_text(ui, porta.to_string());
        }
        // Sem ONVIF as setas somem (não ficam botões mortos); sem saber ainda, ficam apagadas
        let sem = capacidade == Capacidade::SemOnvif;
        self.grdPtz.set_visible(ui, !sem);
        self.trkVelocidade.set_visible(ui, !sem);
        // O painel encolhe junto, e o diagnóstico ganha o espaço das setas
        // A frase do "sem PTZ" tem quatro linhas; as outras, duas
        self.lblPtzEstado.set_height(ui, if sem { 80.0 } else { 44.0 });
        self.grdPtz.set_enabled(ui, ativo);
        self.trkVelocidade.set_enabled(ui, ativo);
        self.lblPtzEstado.set_text(ui, ptz::frase(&capacidade));
        self.data.ptz = capacidade;
    }

    // Confere o PTZ da câmera (uma vez por host), sem segurar a tela
    fn conferir_ptz(&mut self, ui: &mut Ui) {
        let Ok(endereco) = self.endereco(ui) else {
            return;
        };
        if self.data.ptz_host.as_deref() == Some(endereco.host.as_str()) {
            return;
        }
        self.data.ptz_host = Some(endereco.host.clone());
        self.lblPtzEstado
            .set_text(ui, "Procurando o ONVIF desta câmera para o PTZ…");
        let dono = self.form.id();
        ui.background(
            dono,
            move || ptz::verificar(&endereco.host).0,
            move |ui, capacidade| {
                ui.with_form::<FrmRtsp>(dono, move |form, ui| form.aplicar_ptz(ui, capacidade));
            },
        );
    }

    // A câmera ONVIF: o host e as credenciais do endereço, e a porta do campo
    fn camera_onvif(&self, ui: &Ui) -> Result<Camera, String> {
        let e = self.endereco(ui)?;
        let texto = self.edtPortaOnvif.text(ui);
        if texto.trim().is_empty() {
            return Err("Informe a porta ONVIF (ou use Procurar).".into());
        }
        let porta = crate::modulos::rede::ping::ler_porta(&texto)
            .map_err(|erro| format!("ONVIF: {erro}"))?;
        Ok(Camera {
            host: e.host,
            porta,
            usuario: e.usuario,
            senha: e.senha,
        })
    }

    // A direção (x, y) de cada seta
    fn direcao(&self, botao: Button) -> Option<(f64, f64)> {
        let setas = [
            (self.btnPtzNoroEste, (-1.0, 1.0)),
            (self.btnPtzCima, (0.0, 1.0)),
            (self.btnPtzNorDeste, (1.0, 1.0)),
            (self.btnPtzEsquerda, (-1.0, 0.0)),
            (self.btnPtzDireita, (1.0, 0.0)),
            (self.btnPtzSudoEste, (-1.0, -1.0)),
            (self.btnPtzBaixo, (0.0, -1.0)),
            (self.btnPtzSudEste, (1.0, -1.0)),
        ];
        setas.into_iter().find(|(b, _)| *b == botao).map(|(_, d)| d)
    }

    // Toca o endereço no player (RTSP ou MJPEG) no lugar da foto
    fn tocar(&mut self, ui: &mut Ui, url: &str) {
        self.mostrar_video(ui, true);
        self.imgFoto.set_visible(ui, false);
        self.vidCamera.set_visible(ui, true);
        // O zoom pode ter mudado com o vídeo escondido: enquadra depois do layout
        let dono = self.form.id();
        ui.set_timeout(50, move |ui| {
            ui.with_form::<FrmRtsp>(dono, |form, ui| form.enquadrar(ui));
        });
        if let Some(e) = &self.data.no_ar {
            self.lblNoAr.set_text(ui, format!("No ar: {}", e.legivel()));
            self.lblNoAr.set_visible(ui, true);
        }
        // B2: a URL vai no texto do pipeline do GStreamer (aylis-media); com GST_DEBUG
        // ligado, o log dele mostraria a senha. A ponte (Yoosee) não leva senha nenhuma
        if let Some(aviso) = aviso_gst_debug(url, std::env::var_os("GST_DEBUG").is_some()) {
            eprintln!("aurafetch[aviso] {aviso}");
        }
        self.data.ao_vivo = true;
        self.vidCamera.set_file(ui, url);
        // A busca limpa a marca de "fim" que o vídeo anterior deixa na fila do player
        self.vidCamera.seek(ui, 0.0);
        self.vidCamera.play(ui);
        self.data.pronto = false;
        // A detecção ligada recomeça as contas com o vídeo novo
        self.data.status_escrito = None;
        if let Some(t) = &self.data.deteccao {
            t.recomecar();
        }
        self.data.quadros_vistos = (
            crate::modulos::rtsp::quadros::contagem(),
            Some(std::time::Instant::now()),
        );
        self.data.prazo_extra = false;
        self.tmrAoVivo.set_enabled(ui, true);
        self.btnAoVivo.set_text(ui, "Parar");
    }

    // Fecha o vídeo e volta o botão
    fn parar_video(&mut self, ui: &mut Ui) {
        self.data.geracao += 1;
        // O último quadro era do vídeo que parou: a detecção não pode analisá-lo de novo
        crate::modulos::rtsp::quadros::esquecer();
        // A detecção ligada esquece o resultado do vídeo que parou já, sem esperar o tique
        self.data.status_escrito = None;
        if let Some(t) = &self.data.deteccao {
            t.recomecar();
            if let Ok(mut s) = self.data.sobreposicao.lock() {
                s.caixas.clear();
            }
            self.lblDetStatus
                .set_text(ui, "Ligada, mas sem vídeo: clique em Ver ao vivo para analisar.");
        }
        self.data.vigia = vigia::Vigia::default();
        // O decodificador desiste já, mesmo esperando a primeira imagem
        crate::modulos::rtsp::quadros::cancelar();
        self.lblNoAr.set_visible(ui, false);
        self.tmrVigia.set_enabled(ui, false);
        self.tmrAoVivo.set_enabled(ui, false);
        self.vidCamera.stop(ui);
        self.vidCamera.set_file(ui, "");
        self.data.ponte = None;
        self.data.ao_vivo = false;
        self.data.conectando = false;
        self.data.vez.nova();
        self.encerrar_fase(ui);
        self.btnFotoVideo.set_enabled(ui, false);
        crate::modulos::rtsp::quadros::esquecer();
        if let Ok(mut s) = self.data.sobreposicao.lock() {
            s.caixas.clear();
            s.desenhando = None;
            (s.largura, s.altura) = (0, 0);
        }
        // Sem vídeo, as zonas voltam a ser as do endereço do campo
        if self.data.no_ar.take().is_some() {
            self.carregar_zonas(ui);
        }
        self.btnZona.set_text(ui, "Desenhar zona");
        self.btnAoVivo.set_text(ui, "Ver ao vivo");
        self.tabDiagnostico.set_caption(ui, "Diag.");
        self.mostrar_video(ui, false);
        // A thread do decodificador sai no laço seguinte: depois dela, devolve a memória
        ui.set_timeout(1500, |_| crate::compartilhado::memoria::devolver_ao_sistema());
    }

    // Mostra a área do vídeo/foto ou o aviso de nenhuma câmera conectada
    fn mostrar_video(&self, ui: &mut Ui, mostrar: bool) {
        let estado = if mostrar {
            Estado::Pronto
        } else {
            Estado::Vazio {
                titulo: "Nenhuma câmera conectada",
                texto: "Cole o endereço RTSP (ou escolha uma câmera salva) e clique em Ver ao vivo, Foto ou Ver MJPEG.",
                icone: "material:videocam",
            }
        };
        estados::mostrar(ui, self.estVazio.id(), self.pnlVideo.id(), estado);
    }

    // Grava a lista e atualiza o combo
    fn gravar_salvas(&mut self, ui: &mut Ui) -> Result<(), String> {
        self.stoCameras
            .write(ui, CHAVE_SALVAS, &salvas::gravar_lista(&self.data.salvas))?;
        self.atualizar_salvas(ui);
        Ok(())
    }

    // Mostra a lista no combo
    fn atualizar_salvas(&mut self, ui: &mut Ui) {
        // A lista mostra o usuário decodificado (usuário, não usu%C3%A1rio)
        let legiveis: Vec<String> = self
            .data
            .salvas
            .iter()
            .map(|u| {
                endereco::ler(u)
                    .map(|e| e.legivel())
                    .unwrap_or_else(|_| u.clone())
            })
            .collect();
        self.cmbSalvas.set_items(ui, &legiveis);
        self.marcar_salva(ui);
        self.btnRemover
            .set_enabled(ui, !self.data.salvas.is_empty());
    }
    // #endregion

    // Liga ou desliga a detecção de objetos
    pub fn chkDetectar_change(&mut self, ui: &mut Ui, _sender: crate::generated::CheckBox, value: bool) {
        if value {
            self.ligar_deteccao(ui);
        } else {
            self.desligar_deteccao(ui);
        }
    }

    // Uma classe a mais ou a menos nas caixas
    pub fn filtroDeteccao_change(&mut self, ui: &mut Ui, _sender: crate::generated::CheckBox, value: bool) {
        let _ = value;
        self.aplicar_ajustes(ui);
    }

    // A confiança mínima das caixas
    pub fn trkConfianca_change(&mut self, ui: &mut Ui, _sender: crate::generated::TrackBar, value: f64) {
        let _ = value;
        self.aplicar_ajustes(ui);
    }

    // Começa (ou cancela) o desenho de uma zona de alerta
    pub fn btnZona_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.alternar_desenho(ui);
    }

    // Apaga as zonas desta câmera
    pub fn btnApagarZonas_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.apagar_zonas(ui);
    }

    // Abre a pasta das miniaturas no gerenciador de arquivos
    pub fn btnAbrirEventos_click(&mut self, _ui: &mut Ui, _sender: crate::generated::Button) -> Result<(), String> {
        let pasta = crate::modulos::deteccao::eventos::pasta()?;
        std::fs::create_dir_all(&pasta).map_err(|e| e.to_string())?;
        std::process::Command::new("xdg-open")
            .arg(&pasta)
            .spawn()
            .map_err(|e| format!("Não consegui abrir a pasta {}: {e}", pasta.display()))?;
        Ok(())
    }

    // Apaga o histórico de alertas e as miniaturas
    pub fn btnApagarAlertas_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.apagar_eventos(ui);
    }

    // Mostra a miniatura do alerta escolhido
    pub fn lstAlertas_change(&mut self, ui: &mut Ui, _sender: crate::generated::ListBox, value: String) {
        let _ = value;
        let i = self.lstAlertas.item_index(ui);
        if i >= 0 {
            self.mostrar_miniatura(ui, i as usize);
        }
    }

    // Troca entre a imagem principal (/onvif1) e a leve (/onvif2)
    pub fn cmbQualidade_change(&mut self, ui: &mut Ui, _sender: crate::generated::ComboBox, value: String) -> Result<(), String> {
        let _ = value;
        let leve = self.cmbQualidade.item_index(ui) == 1;
        let url = self.edtUrl.text(ui);
        let Some(nova) = tela_deteccao::trocar_qualidade(&url, leve) else {
            self.memDiagnostico.set_text(
                ui,
                "A qualidade troca /onvif1 (principal) por /onvif2 (leve) no fim do endereço; \
                 este endereço não termina em nenhum dos dois.",
            );
            return Ok(());
        };
        if nova != url {
            // Só o vídeo que está no ar é trocado: o campo pode ter outra câmera
            let estava = self.data.ao_vivo
                && self.data.pronto
                && self.data.no_ar == endereco::ler(&url).ok();
            self.edtUrl.set_text(ui, nova);
            if estava {
                self.parar_video(ui);
                self.btnAoVivo_click(ui, self.btnAoVivo)?;
                self.data.qualidade_anterior = Some(url);
            }
        }
        Ok(())
    }

    // Guarda o quadro do vídeo como a foto
    pub fn btnFotoVideo_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) -> Result<(), String> {
        self.foto_do_video(ui)
    }

    // Um clique no vídeo: um canto da zona sendo desenhada
    pub fn vidCamera_pointer_down(&mut self, ui: &mut Ui, _sender: crate::generated::VideoPlayer, value: aylis::prelude::PointerEvent) {
        self.clique_na_zona(ui, value.position.x, value.position.y, value.click_count >= 2);
    }

    // Atualiza as caixas, o status e os alertas da detecção
    pub fn tmrDeteccao_timer(&mut self, ui: &mut Ui, _sender: crate::generated::Timer) {
        self.atualizar_deteccao(ui);
    }
}

// #region Auxiliares sem tela
// Manda um comando de PTZ em segundo plano e mostra a falha, se houver
fn enviar_ptz(
    ui: &mut Ui,
    dono: ComponentId,
    comando: impl FnOnce() -> Result<(), String> + Send + 'static,
) {
    ui.background(dono, comando, |ui, resultado| {
        if let Err(erro) = resultado {
            message_dlg(ui, &erro, DlgKind::Error, &[ModalResult::Ok], |_, _| {});
        }
    });
}

// O texto da fase: "Abrindo…\n\n⏱ 7 s de 15 s · tentativa 2 de 6 da ponte"
fn texto_da_fase(base: &str, passados: u64, prazo: Option<u64>, tentativa: u32) -> String {
    let tempo = match prazo {
        Some(p) => format!("⏱ {passados} s de {p} s"),
        None => format!("⏱ {passados} s"),
    };
    let ponte = if tentativa > 1 {
        format!(
            " · tentativa {tentativa} de {} (a câmera ainda solta a sessão anterior)",
            crate::modulos::rtsp::ponte::TENTATIVAS
        )
    } else {
        String::new()
    };
    format!("{base}\n\n{tempo}{ponte}")
}

// O pedido de confirmação é de agora há pouco? (o segundo clique de um duplo clique)
fn cedo_demais(desde: Option<std::time::Instant>) -> bool {
    desde.is_some_and(|t| t.elapsed().as_millis() < CONFIRMAR_DEPOIS_MS)
}

// "(nenhum)" para um texto vazio
fn vazio(texto: &str) -> &str {
    if texto.is_empty() { "(nenhum)" } else { texto }
}
// #endregion

// Aviso quando o log do GStreamer (GST_DEBUG) pode mostrar a senha que vai na URL
fn aviso_gst_debug(url: &str, gst_debug: bool) -> Option<&'static str> {
    let com_senha = url
        .split_once("://")
        .and_then(|(_, resto)| resto.split('/').next())
        .is_some_and(|autoridade| autoridade.contains('@'));
    (gst_debug && com_senha).then_some(
        "GST_DEBUG está ligado: o log do GStreamer mostra a URL da câmera com a senha.",
    )
}

// Largura do painel lateral e dos botões Salvar/Remover para a largura da tela
fn medidas_estreitas(largura: f64) -> (f64, f64) {
    if largura < 900.0 {
        (280.0, 84.0)
    } else {
        (320.0, 100.0)
    }
}

#[cfg(test)]
mod testes {
    // O relógio da fase: tempo, prazo e a tentativa da ponte só da segunda em diante
    #[test]
    fn texto_da_fase_com_relogio() {
        assert_eq!(
            super::texto_da_fase("Abrindo…", 7, Some(15), 1),
            "Abrindo…\n\n⏱ 7 s de 15 s"
        );
        assert_eq!(
            super::texto_da_fase("Conectando…", 3, None, 2),
            "Conectando…\n\n⏱ 3 s · tentativa 2 de 6 (a câmera ainda solta a sessão anterior)"
        );
    }

    // Só avisa com GST_DEBUG ligado e senha na URL (a ponte não tem senha)
    #[test]
    fn aviso_de_senha_no_gst_debug() {
        assert!(super::aviso_gst_debug("rtsp://admin:x@10.0.0.1/a", true).is_some());
        assert!(super::aviso_gst_debug("rtsp://admin:x@10.0.0.1/a", false).is_none());
        assert!(super::aviso_gst_debug("rtsp://127.0.0.1:5000/af-1/onvif1", true).is_none());
    }

}
