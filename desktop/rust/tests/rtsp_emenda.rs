//! A tela cinza do H.265, de ponta a ponta: uma câmera falsa manda vídeo de verdade com
//! quadros perdidos, e o decodificador do app (GStreamer) mostra o que o usuário veria. Sem a
//! emenda a imagem perde a cor até o próximo quadro-chave; com ela, não.
//!
//! O vídeo é sintético (`tests/dados/cena_h265.h265`, 90 quadros, um quadro-chave a cada 30):
//! ffmpeg -f lavfi -i testsrc2=s=320x180:r=15:d=6 -c:v libx265 -b:v 250k -pix_fmt yuv420p
//!   -x265-params keyint=30:min-keyint=30:scenecut=0:bframes=0:open-gop=0:repeat-headers=1:slices=2:ref=1:info=0
//!
//! `servir` (ignorado) deixa a mesma câmera no ar para o QA na tela:
//! AURAFETCH_CAMERA_PORTA=8654 cargo test --test rtsp_emenda servir -- --ignored --nocapture

use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

mod camera_falsa;

use aura_fetch::modulos::rtsp::gstreamer::VideoRtsp;
use aura_fetch::modulos::rtsp::{endereco, ponte::Ponte};
use aylis::media::{MediaSource, VideoDecoder};
use camera_falsa::{CENA, Camera, quadros, url};

/// O vídeo da tela é um só no processo: os testes que o usam vão um por vez.
static VEZ: Mutex<()> = Mutex::new(());

// #region O que o usuário vê
// A cor média (0 = cinza) de cada quadro que o decodificador do app mostra; None sem GStreamer
fn cores(url: &str) -> Option<Vec<u32>> {
    let url = url.to_string();
    let (envio, chegada) = std::sync::mpsc::channel();
    // Numa thread, com prazo: um vídeo preso falha o teste em vez de travar a suíte
    thread::spawn(move || {
        let mut d = match VideoRtsp::abrir(&url, Box::new(|| false)) {
            Ok(d) => d,
            Err(e) => {
                let _ = envio.send(Err(e));
                return;
            }
        };
        while let Some(f) = d.next_frame() {
            let (_, _, p) = f.image.source().to_rgba8().unwrap();
            let soma: u64 = p
                .chunks_exact(4)
                .map(|c| (c[..3].iter().max().unwrap() - c[..3].iter().min().unwrap()) as u64)
                .sum();
            if envio
                .send(Ok((soma / (p.len() as u64 / 4)) as u32))
                .is_err()
            {
                return;
            }
        }
        // O motivo do decodificador, para a falha não ser só "nenhum quadro"
        if let Some(e) = d.error() {
            let _ = envio.send(Err(e));
        }
    });
    let mut cores = Vec::new();
    // A primeira imagem espera o GStreamer carregar o decodificador do disco
    let mut prazo = Duration::from_secs(90);
    while let Ok(quadro) = chegada.recv_timeout(prazo) {
        match quadro {
            Ok(cor) => cores.push(cor),
            Err(e) if e.contains("não instalado") || e.contains("GStreamer: falta") => {
                eprintln!("PULADO: {e}");
                return None;
            }
            Err(e) => panic!("o vídeo não abriu: {e}"),
        }
        prazo = Duration::from_secs(4);
    }
    assert!(!cores.is_empty(), "nenhum quadro");
    Some(cores)
}

// Assiste pela ponte e confere que nenhum quadro ficou cinza
fn sem_cinza(camera: Camera, no_minimo: usize) {
    let porta = camera.ligar(0);
    let e = endereco::ler(&url(porta)).unwrap();
    let ponte = if camera.sem_describe {
        Ponte::iniciar(e)
    } else {
        Ponte::iniciar_padrao(e)
    }
    .unwrap();
    assert_eq!(ponte.sem_describe, camera.sem_describe);
    let Some(cores) = cores(&ponte.url) else {
        return;
    };
    let menor = cores.iter().min().unwrap();
    assert!(*menor > COLORIDO, "quadro cinza: {cores:?}");
    assert!(cores.len() >= no_minimo, "{} quadros", cores.len());
}

/// A cena tem cor média perto de 240; a tela cinza começa abaixo de 30.
const COLORIDO: u32 = 150;
// #endregion

// #region Testes
// O controle: sem a ponte, o quadro-chave perdido deixa a tela cinza. Um libav mais novo (visto no
// GStreamer 1.28.10) já disfarça a perda sozinho: aí não há defeito a mostrar
#[test]
fn sem_a_emenda_a_tela_fica_cinza() {
    let camera = Camera {
        perdidos: vec![30],
        ..Default::default()
    };
    let porta = camera.ligar(0);
    let Some(cores) = cores(&url(porta)) else {
        return;
    };
    let sem_cor = cores.iter().filter(|c| **c < COLORIDO).count();
    if sem_cor == 0 {
        eprintln!("este decodificador disfarça a perda sem a ponte ({} quadros)", cores.len());
        return;
    }
    assert!(
        sem_cor > 20 && cores.iter().min() < Some(&30),
        "esperava a tela cinza: {cores:?}"
    );
}

// Sem perda, a ponte não muda nada: os 90 quadros, todos coloridos
#[test]
fn sem_perda_passa_tudo() {
    sem_cinza(Camera::default(), 88);
}

// Quadro-chave perdido na câmera (sem buraco no RTP), nos dois caminhos
#[test]
fn quadro_chave_perdido_na_camera() {
    for sem_describe in [false, true] {
        sem_cinza(
            Camera {
                sem_describe,
                perdidos: vec![30],
                ..Default::default()
            },
            87,
        );
    }
}

// Quadro-chave e quadros comuns perdidos na rede (com buraco no RTP), com senha
#[test]
fn quadros_perdidos_na_rede() {
    sem_cinza(
        Camera {
            com_senha: true,
            na_rede: true,
            perdidos: vec![1, 12, 13, 14, 30, 47, 60, 61],
            ..Default::default()
        },
        80,
    );
}

// Quadros que perdem um pedaço (o quadro-chave e um comum)
#[test]
fn quadros_pela_metade() {
    sem_cinza(
        Camera {
            sem_describe: true,
            na_rede: true,
            furados: vec![30, 60, 75],
            ..Default::default()
        },
        85,
    );
}

// Na tela, sem ligar a detecção: a zona é desenhada, um duplo clique não a apaga, e a
// qualidade que a câmera não tem devolve o vídeo que funcionava
#[test]
fn zona_e_qualidade_na_tela() {
    let _vez = VEZ.lock().unwrap_or_else(|e| e.into_inner());
    use aura_fetch::generated::*;
    use aylis::prelude::handles::Handle;
    let camera = Camera {
        repete: true,
        pausa: Duration::from_millis(30),
        ..Default::default()
    };
    let porta = camera.ligar(0);
    // Como na abertura da tela (aqui o form é criado sem o show)
    aura_fetch::modulos::rtsp::quadros::instalar();
    let mut app = aura_fetch::app_de_teste().expect("app");
    FrmRtsp::create(&mut app.ui).expect("rtsp");
    let mut h = app.headless();
    h.resize(1280.0, 800.0);
    h.settle();
    let f = FrmRtsp::components(&h.ui).expect("rtsp");
    f.edtUrl.set_text(&mut h.ui, url(porta));
    h.settle();
    assert!(h.ui.click(f.btnAoVivo.id()));
    // Espera o diagnóstico ter o texto (em tempo real)
    let ate = |h: &mut aylis::headless::Headless, trecho: &str| {
        let limite = std::time::Instant::now() + Duration::from_secs(150);
        loop {
            thread::sleep(Duration::from_millis(100));
            h.advance(0.1);
            let texto = f.memDiagnostico.text(&h.ui);
            if texto.contains(trecho) {
                return texto;
            }
            // Máquina ocupada: passou do prazo da tela; insiste, como o usuário
            if texto.contains("não começou no prazo") {
                assert!(h.ui.click(f.btnAoVivo.id()));
            }
            assert!(
                std::time::Instant::now() < limite,
                "sem \"{trecho}\": {texto}"
            );
        }
    };
    ate(&mut h, "✔ Ao vivo");
    f.tabLateral.set_tab_index(&mut h.ui, 1);
    h.settle();
    assert!(h.ui.click(f.btnZona.id()));
    let r = h.ui.absolute_rect(f.vidCamera.id()).unwrap();
    // Direto no form: o click_at do Headless clica na janela principal, e redesenhar entre os
    // cliques passaria do prazo do clique duplo
    let raiz = h.ui.root_of(f.form.id());
    let clicar = |h: &mut aylis::headless::Headless, x: f32, y: f32| {
        let clique = aylis::prelude::PointerEvent {
            position: aylis::prelude::PointF::new(r.x + r.width * x, r.y + r.height * y),
            button: aylis::prelude::PointerButton::Primary,
            ..Default::default()
        };
        h.ui.pointer_down(raiz, clique);
        h.ui.pointer_up(raiz, clique);
        let dica = f.lblZonasDica.text(&h.ui);
        assert!(!dica.contains("clique de novo"), "{dica}");
        assert!(!dica.contains("fora da imagem"), "{dica}");
    };
    for (x, y) in [(0.4, 0.4), (0.6, 0.4), (0.6, 0.6), (0.4, 0.6), (0.4, 0.6)] {
        clicar(&mut h, x, y);
    }
    h.settle();
    assert!(
        f.lblZonasDica.text(&h.ui).starts_with("1 zona"),
        "{}",
        f.lblZonasDica.text(&h.ui)
    );
    // Dois cliques seguidos em Apagar: a zona fica; o Confirmar, depois de um tempo, apaga
    assert!(h.ui.click(f.btnApagarZonas.id()));
    assert!(h.ui.click(f.btnApagarZonas.id()));
    h.settle();
    assert_eq!(f.btnApagarZonas.text(&h.ui), "Confirmar");
    thread::sleep(Duration::from_millis(600));
    assert!(h.ui.click(f.btnApagarZonas.id()));
    h.settle();
    assert!(f.lblZonasDica.text(&h.ui).starts_with("Sem zonas"));
    // Só existe /onvif1 nesta câmera
    f.cmbQualidade.set_item_index(&mut h.ui, 1);
    let texto = ate(&mut h, "voltou para a anterior");
    assert!(texto.contains("✔ Ao vivo"), "{texto}");
    assert_eq!(f.edtUrl.text(&h.ui), url(porta));
    assert_eq!(f.cmbQualidade.item_index(&h.ui), 0);
    assert!(h.ui.click(f.btnAoVivo.id()));
    h.settle();
}

// Fechar com a fila cheia (a tela parou de ler) não pode prender a thread do vídeo
#[test]
fn fechar_com_a_fila_cheia() {
    let camera = Camera {
        repete: true,
        pausa: Duration::ZERO,
        ..Default::default()
    };
    let porta = camera.ligar(0);
    let (envio, chegada) = std::sync::mpsc::channel();
    const VIDEOS: u64 = 6;
    for i in 0..VIDEOS {
        let (endereco, envio) = (url(porta), envio.clone());
        thread::spawn(move || {
            let mut d = match VideoRtsp::abrir(&endereco, Box::new(|| false)) {
                Ok(d) => d,
                Err(e) => return envio.send((i, Err(e))).unwrap(),
            };
            let imagem = d.next_frame().is_some();
            envio
                .send((i, Ok(if imagem { "imagem" } else { "sem imagem" })))
                .unwrap();
            // Ninguém lê: a saída, o decodificador e o RTSP enchem
            thread::sleep(Duration::from_millis(4000 + 500 * i));
            drop(d);
            envio.send((i, Ok("fechou"))).unwrap();
        });
    }
    let mut passos = Vec::new();
    while passos.len() < VIDEOS as usize * 2 {
        match chegada.recv_timeout(Duration::from_secs(90)) {
            Ok((_, Err(e))) if e.contains("não instalado") => return eprintln!("PULADO: {e}"),
            Ok((i, Err(e))) => panic!("o vídeo {i} não abriu: {e}"),
            Ok((i, Ok(passo))) => passos.push((i, passo)),
            Err(_) => panic!("vídeo preso; o que andou: {passos:?}"),
        }
    }
    assert!(passos.iter().all(|p| p.1 != "sem imagem"), "{passos:?}");
}

// Um vídeo aberto logo depois do outro não herda o "fim" do anterior: o decodificador antigo
// termina antes, e a busca do player não mexe na conexão
#[test]
fn abrir_de_novo_nao_encerra_o_video() {
    let _vez = VEZ.lock().unwrap_or_else(|e| e.into_inner());
    use aura_fetch::modulos::rtsp::quadros;
    quadros::instalar();
    let camera = Camera {
        repete: true,
        pausa: Duration::from_millis(20),
        ..Default::default()
    };
    let porta = camera.ligar(0);
    for _ in 0..3 {
        let e = endereco::ler(&url(porta)).unwrap();
        let ponte = Ponte::iniciar_padrao(e).unwrap();
        let fonte = MediaSource::File(ponte.url.clone().into());
        let Ok(mut d) = aylis::media::open_video(&fonte) else {
            eprintln!("PULADO: sem GStreamer");
            return;
        };
        for i in 0..20 {
            assert!(d.next_frame().is_some(), "o vídeo terminou no quadro {i}");
            d.seek(0.0);
        }
    }
}

// A câmera falsa no ar para o QA na tela. AURAFETCH_CAMERA_PORTA (a porta; na seguinte, a que
// recusa o DESCRIBE), AURAFETCH_CAMERA_CENA (outro .h265 a 15 q/s), AURAFETCH_CAMERA_MINUTOS
#[test]
#[ignore = "serve a câmera falsa até o prazo"]
fn servir() {
    let var = |n: &str| std::env::var(n).ok();
    let numero = |n: &str, padrao: u16| var(n).and_then(|v| v.parse().ok()).unwrap_or(padrao);
    let porta = numero("AURAFETCH_CAMERA_PORTA", 8654);
    let cena = var("AURAFETCH_CAMERA_CENA").map_or(CENA.to_vec(), |c| std::fs::read(c).unwrap());
    let total = quadros(&cena).len();
    let camera = Camera {
        com_senha: true,
        // Um quadro-chave sim, um não, e um quadro comum por segundo
        perdidos: (0..total).filter(|i| i % 60 == 30 || i % 15 == 7).collect(),
        pausa: Duration::from_millis(66),
        repete: true,
        cena: Arc::new(cena),
        ..Default::default()
    };
    camera.ligar(porta);
    let yoosee = Camera {
        sem_describe: true,
        com_senha: false,
        ..camera
    };
    yoosee.ligar(porta + 1);
    eprintln!(
        "câmeras falsas em {porta} (padrão, admin/teste) e {} (sem DESCRIBE)",
        porta + 1
    );
    thread::sleep(Duration::from_secs(
        60 * numero("AURAFETCH_CAMERA_MINUTOS", 60) as u64,
    ));
}
// #endregion
