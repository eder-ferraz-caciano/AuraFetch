//! RTSP: a lista de câmeras acompanha o campo, a senha do caminho não aparece nem é gravada, o
//! foco não cai no botão ao lado, o zoom vale com o vídeo parado e o vídeo cancelado não deixa
//! threads nem conexões presas.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Mutex, MutexGuard};
use std::thread;
use std::time::{Duration, Instant};

use aura_fetch::generated::*;
use aura_fetch::modulos::rtsp::quadros;
use aylis::headless::Headless;
use aylis::media::MediaSource;
use aylis::prelude::handles::Handle;
use aylis::prelude::{ComponentId, PropValue};

// #region Auxiliares
/// O estado do vídeo é do processo inteiro: um teste por vez.
static VEZ: Mutex<()> = Mutex::new(());

// Espera a vez deste teste
fn vez() -> MutexGuard<'static, ()> {
    VEZ.lock().unwrap_or_else(|e| e.into_inner())
}

// O texto de um componente
fn texto(h: &Headless, id: ComponentId) -> String {
    match h.ui.get_prop(id, "text").unwrap() {
        PropValue::String(t) => t,
        outro => panic!("{outro:?}"),
    }
}

// Espera em tempo real (as threads de segundo plano são de verdade)
fn esperar(h: &mut Headless, segundos: f64) {
    for _ in 0..(segundos * 10.0) as usize {
        thread::sleep(Duration::from_millis(100));
        h.advance(0.1);
    }
}

// Uma câmera falsa que responde sempre o mesmo código (0: fica muda); devolve a porta
fn camera(codigo: u16) -> u16 {
    let escuta = TcpListener::bind("127.0.0.1:0").unwrap();
    let porta = escuta.local_addr().unwrap().port();
    thread::spawn(move || {
        for c in escuta.incoming() {
            let mut c = c.unwrap();
            thread::spawn(move || {
                let mut b = [0u8; 4096];
                while let Ok(n) = c.read(&mut b) {
                    if n == 0 {
                        return;
                    }
                    if codigo == 0 {
                        continue;
                    }
                    let pedido = String::from_utf8_lossy(&b[..n]).to_string();
                    let cseq = pedido
                        .lines()
                        .find(|l| l.starts_with("CSeq"))
                        .unwrap_or("CSeq: 1")
                        .to_string();
                    let codigo = if pedido.starts_with("OPTIONS") {
                        200
                    } else {
                        codigo
                    };
                    let _ = write!(
                        c,
                        "RTSP/1.0 {codigo} X\r\n{cseq}\r\nContent-Length: 0\r\n\r\n"
                    );
                }
            });
        }
    });
    porta
}

// Quantas threads e descritores este processo tem
fn recursos() -> (usize, usize) {
    let contar = |p| std::fs::read_dir(p).map_or(0, |d| d.count());
    (contar("/proc/self/task"), contar("/proc/self/fd"))
}
// #endregion

// #region Câmeras salvas
// Depois de Salvar a lista mostra a câmera do campo; depois de Remover, nenhuma
#[test]
fn lista_acompanha_o_campo() {
    let _vez = vez();
    let mut app = aura_fetch::app_de_teste().expect("app");
    FrmRtsp::create(&mut app.ui).expect("rtsp");
    let mut h = app.headless();
    h.resize(1280.0, 800.0);
    h.settle();
    let f = FrmRtsp::components(&h.ui).expect("rtsp");
    for n in 1..=3 {
        f.edtUrl
            .set_text(&mut h.ui, format!("rtsp://a:s{n}@192.0.2.{n}:554/x"));
        h.settle();
        assert!(h.ui.click(f.btnSalvar.id()));
        h.settle();
        assert_eq!(f.cmbSalvas.item_index(&h.ui), 0, "a nova fica no topo");
        // Marcar o combo não troca o campo (a senha digitada continua lá)
        assert_eq!(
            texto(&h, f.edtUrl.id()),
            format!("rtsp://a:s{n}@192.0.2.{n}:554/x")
        );
    }
    // Endereço que não é de nenhuma: a lista desmarca; o de uma salva: marca
    f.edtUrl.set_text(&mut h.ui, "rtsp://192.0.2.9/novo");
    h.settle();
    assert_eq!(f.cmbSalvas.item_index(&h.ui), -1);
    f.edtUrl.set_text(&mut h.ui, "rtsp://a:zz@192.0.2.1/x");
    h.settle();
    assert_eq!(f.cmbSalvas.item_index(&h.ui), 2);
    // Remover tira a do campo e não passa para a seguinte
    assert!(h.ui.click(f.btnRemover.id()));
    h.settle();
    thread::sleep(Duration::from_millis(600));
    for _ in 0..4 {
        h.ui.click(f.btnRemover.id());
        h.settle();
    }
    assert_eq!(f.cmbSalvas.item_index(&h.ui), -1);
    assert_eq!(f.cmbSalvas.items(&h.ui).len(), 2);
    // Escolher outra põe o endereço dela no campo
    f.cmbSalvas.set_item_index(&mut h.ui, 1);
    h.settle();
    assert_eq!(texto(&h, f.edtUrl.id()), "rtsp://a@192.0.2.2:554/x");
}

// Senha no caminho: não aparece no diagnóstico nem na lista, e o campo não a perde
#[test]
fn senha_no_caminho_nao_aparece() {
    let _vez = vez();
    let mut app = aura_fetch::app_de_teste().expect("app");
    FrmRtsp::create(&mut app.ui).expect("rtsp");
    let mut h = app.headless();
    h.resize(1280.0, 800.0);
    h.settle();
    let f = FrmRtsp::components(&h.ui).expect("rtsp");
    let porta = camera(404);
    for caminho in [
        "?user=admin&password=S3gredo",
        "user=admin_password=S3gredo",
    ] {
        f.edtUrl
            .set_text(&mut h.ui, format!("rtsp://127.0.0.1:{porta}/{caminho}"));
        h.settle();
        assert!(!texto(&h, f.memDiagnostico.id()).contains("S3gredo"));
        assert!(h.ui.click(f.btnAoVivo.id()));
        esperar(&mut h, 1.5);
        let diagnostico = texto(&h, f.memDiagnostico.id());
        assert!(diagnostico.contains("404"), "{diagnostico}");
        assert!(!diagnostico.contains("S3gredo"), "{diagnostico}");
        assert!(h.ui.click(f.btnSalvar.id()));
        h.settle();
        let itens = format!("{:?}", f.cmbSalvas.items(&h.ui));
        assert!(
            itens.contains("***") && !itens.contains("S3gredo"),
            "{itens}"
        );
        assert!(texto(&h, f.edtUrl.id()).contains("S3gredo"));
    }
    // Escolhida da lista, falta a senha: diz isso em vez de mandar *** para a câmera
    f.edtUrl.set_text(&mut h.ui, "");
    h.settle();
    f.cmbSalvas.set_item_index(&mut h.ui, 0);
    h.settle();
    assert!(texto(&h, f.memDiagnostico.id()).contains("Digite a senha"));
    assert!(h.ui.click(f.btnAoVivo.id()));
    h.settle();
    assert!(texto(&h, f.memDiagnostico.id()).contains("Troque o ***"));
}
// #endregion

// #region Testar e zoom
// Testar não entrega o foco ao Ver ao vivo, e o 404 não vem com outro motivo atrás
#[test]
fn testar_guarda_o_foco_e_um_motivo_so() {
    let _vez = vez();
    let mut app = aura_fetch::app_de_teste().expect("app");
    FrmRtsp::create(&mut app.ui).expect("rtsp");
    let mut h = app.headless();
    h.resize(1280.0, 800.0);
    h.settle();
    let f = FrmRtsp::components(&h.ui).expect("rtsp");
    f.edtUrl
        .set_text(&mut h.ui, format!("rtsp://localhost:{}/nada", camera(404)));
    h.settle();
    assert!(h.ui.set_focus(f.btnTestar.id()));
    assert!(h.ui.click(f.btnTestar.id()));
    h.settle();
    assert_ne!(h.ui.focused(f.form.id()), Some(f.btnAoVivo.id()));
    let inicio = Instant::now();
    while !f.btnTestar.enabled(&h.ui) && inicio.elapsed() < Duration::from_secs(30) {
        esperar(&mut h, 0.2);
    }
    h.settle();
    assert_eq!(h.ui.focused(f.form.id()), Some(f.btnTestar.id()));
    let diagnostico = texto(&h, f.memDiagnostico.id());
    assert!(diagnostico.contains("404"), "{diagnostico}");
    assert!(!diagnostico.contains("sem DESCRIBE"), "{diagnostico}");
}

// Zoom mudado com o vídeo escondido: o próximo vídeo ocupa o quadro inteiro
#[test]
fn zoom_com_o_video_parado() {
    let _vez = vez();
    quadros::instalar();
    let mut app = aura_fetch::app_de_teste().expect("app");
    FrmRtsp::create(&mut app.ui).expect("rtsp");
    let mut h = app.headless();
    h.resize(1280.0, 800.0);
    h.settle();
    let f = FrmRtsp::components(&h.ui).expect("rtsp");
    f.trkZoom.set_value(&mut h.ui, 2.0);
    h.settle();
    f.edtUrl
        .set_text(&mut h.ui, format!("rtsp://127.0.0.1:{}/x", camera(400)));
    h.settle();
    // A câmera recusa o DESCRIBE: o vídeo abre pela ponte e mostra o quadro
    assert!(h.ui.click(f.btnAoVivo.id()));
    let inicio = Instant::now();
    while !f.pnlVideo.visible(&h.ui) && inicio.elapsed() < Duration::from_secs(10) {
        esperar(&mut h, 0.1);
    }
    esperar(&mut h, 0.2);
    assert!(
        f.pnlVideo.visible(&h.ui),
        "{}",
        texto(&h, f.memDiagnostico.id())
    );
    assert!(texto(&h, f.lblNoAr.id()).starts_with("No ar: rtsp://127.0.0.1"));
    let quadro = h.ui.absolute_rect(f.pnlVideo.id()).unwrap();
    assert!(quadro.width > 300.0);
    assert!((f.vidCamera.width(&h.ui) - quadro.width as f64 * 2.0).abs() < 2.0);
    assert!(h.ui.click(f.btnAoVivo.id()));
    h.settle();
    assert!(!f.lblNoAr.visible(&h.ui));
}
// #endregion

// #region Vídeo cancelado
// Cancelar antes da primeira imagem solta a thread, o pipeline e as conexões
#[test]
fn cancelar_a_abertura_solta_tudo() {
    let _vez = vez();
    quadros::instalar();
    let porta = camera(0);
    // Abre num fio à parte, cancela e espera ele sair
    let ciclo = || {
        let fonte = MediaSource::File(format!("rtsp://127.0.0.1:{porta}/x").into());
        let fio = thread::spawn(move || {
            aylis::media::open_video(&fonte).map(|mut d| d.next_frame().is_some())
        });
        thread::sleep(Duration::from_millis(300));
        quadros::cancelar();
        let inicio = Instant::now();
        while !fio.is_finished() && inicio.elapsed() < Duration::from_secs(30) {
            thread::sleep(Duration::from_millis(20));
        }
        assert!(fio.is_finished(), "o vídeo cancelado continua preso");
        assert_eq!(quadros::abertos(), 0);
    };
    for _ in 0..3 {
        ciclo();
    }
    thread::sleep(Duration::from_millis(500));
    let antes = recursos();
    for _ in 0..10 {
        ciclo();
    }
    thread::sleep(Duration::from_millis(500));
    let depois = recursos();
    assert!(
        depois.0 <= antes.0 + 3 && depois.1 <= antes.1 + 5,
        "threads e descritores: {antes:?} → {depois:?}"
    );
}
// #endregion

// #region Senha recusada e confirmação
// Porta sem câmera: a falha sai como o fim do vídeo, sem passar ao decodificador do sistema
#[test]
fn falha_nao_cai_no_decodificador_do_sistema() {
    let _vez = vez();
    quadros::instalar();
    let porta = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let fonte = MediaSource::File(format!("rtsp://127.0.0.1:{porta}/x").into());
    let mut video = aylis::media::open_video(&fonte).expect("um vídeo encerrado, não um erro");
    assert!(video.next_frame().is_none());
    assert!(video.error().is_some());
}

// Senha recusada no Ver ao vivo: diz o 401 e onde pôr a senha, não o erro cru do GStreamer
#[test]
fn senha_recusada_diz_o_motivo() {
    let _vez = vez();
    quadros::instalar();
    let mut app = aura_fetch::app_de_teste().expect("app");
    FrmRtsp::create(&mut app.ui).expect("rtsp");
    let mut h = app.headless();
    h.resize(1280.0, 800.0);
    h.settle();
    let f = FrmRtsp::components(&h.ui).expect("rtsp");
    f.edtUrl
        .set_text(&mut h.ui, format!("rtsp://127.0.0.1:{}/x", camera(401)));
    h.settle();
    assert!(h.ui.click(f.btnAoVivo.id()));
    let inicio = Instant::now();
    while !texto(&h, f.memDiagnostico.id()).starts_with('✖')
        && inicio.elapsed() < Duration::from_secs(40)
    {
        esperar(&mut h, 0.1);
    }
    let diagnostico = texto(&h, f.memDiagnostico.id());
    assert!(diagnostico.contains("401"), "{diagnostico}");
    assert!(diagnostico.contains("usuário:senha@"), "{diagnostico}");
    assert!(!diagnostico.contains("Unhandled"), "{diagnostico}");
}

// O Tab segue a tela: endereço, Ver ao vivo, Testar. No app inteiro: a ordem vale a partir da
// janela principal, e não do form embutido
#[test]
fn tab_na_ordem_da_tela() {
    use aura_fetch::generated::FrmPrincipal;
    let _vez = vez();
    let app = aura_fetch::app_de_teste().expect("app");
    let mut h = app.headless();
    h.resize(1280.0, 800.0);
    h.settle();
    let principal = FrmPrincipal::components(&h.ui).expect("principal");
    principal.navFerramentas.set_item_index(&mut h.ui, 2);
    // A pilha cria a tela num timer
    h.advance(0.5);
    h.settle();
    let pilha = principal.pilhaFerramentas.id();
    let tela = h.ui.hosted_forms(pilha, 2)[0];
    let f = FrmRtsp::components_of(&h.ui, tela).expect("rtsp");
    let raiz = h.ui.root_of(f.edtUrl.id());
    assert_ne!(raiz, tela, "a tela não está embutida");
    assert!(h.ui.set_focus(f.edtUrl.id()));
    for (nome, id) in [
        ("Ver ao vivo", f.btnAoVivo.id()),
        ("Testar", f.btnTestar.id()),
    ] {
        h.press(aylis::prelude::Key::Tab);
        assert_eq!(h.ui.focused(raiz), Some(id), "{nome}");
    }
}
// #endregion
