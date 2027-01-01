//! A sessão RTSP na câmera: aviso de sessão viva, TEARDOWN e senha recusada. O player aqui é um
//! cliente RTSP simples: nada de GStreamer neste processo (o motivo está em `camera_falsa`).

mod camera_falsa;

use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::atomic::Ordering;
use std::thread;
use std::time::{Duration, Instant};

use aura_fetch::modulos::rtsp::{endereco, ponte::Ponte};
use camera_falsa::{Camera, url};

// #region Player
/// Um player que só conversa RTSP com a ponte.
struct Player {
    conexao: TcpStream,
    url: String,
}

impl Player {
    // Conecta na ponte
    fn novo(ponte: &Ponte) -> Player {
        let servidor = ponte.url.strip_prefix("rtsp://").unwrap();
        let conexao = TcpStream::connect(servidor.split('/').next().unwrap()).unwrap();
        conexao
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        Player {
            conexao,
            url: ponte.url.clone(),
        }
    }

    // Manda um pedido
    fn pedir(&mut self, metodo: &str) -> std::io::Result<()> {
        write!(
            self.conexao,
            "{metodo} {} RTSP/1.0\r\nCSeq: 1\r\nTransport: RTP/AVP/TCP;unicast;interleaved=0-1\r\n\r\n",
            self.url
        )
    }

    // Lê o que chegou; 0 quando a ponte fechou
    fn ler(&mut self) -> std::io::Result<usize> {
        self.conexao.read(&mut [0u8; 65536])
    }

    // Pede o vídeo até ele chegar
    fn tocar(&mut self) -> std::io::Result<()> {
        for metodo in ["DESCRIBE", "SETUP", "PLAY"] {
            self.pedir(metodo)?;
            if self.ler()? == 0 {
                return Err(std::io::ErrorKind::UnexpectedEof.into());
            }
        }
        self.ler().map(|_| ())
    }
}

// Abre a ponte do jeito que a câmera aceita
fn abrir(porta: u16, sem_describe: bool) -> Ponte {
    let e = endereco::ler(&url(porta)).unwrap();
    if sem_describe {
        Ponte::iniciar(e).unwrap()
    } else {
        Ponte::iniciar_padrao(e).unwrap()
    }
}

// Confere que a câmera recebeu `n` TEARDOWN ao todo
fn conferir_encerradas(camera: &Camera, n: usize) {
    let inicio = Instant::now();
    while camera.encerradas.load(Ordering::SeqCst) < n && inicio.elapsed() < Duration::from_secs(5)
    {
        thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(camera.encerradas.load(Ordering::SeqCst), n, "TEARDOWN");
}
// #endregion

// #region Testes
// A sessão recebe o aviso de viva, e fechar o vídeo a encerra na câmera
#[test]
fn sessao_viva_e_encerrada() {
    let camera = Camera {
        com_senha: true,
        repete: true,
        ..Default::default()
    };
    let ponte = abrir(camera.ligar(0), false);
    let mut player = Player::novo(&ponte);
    player.tocar().unwrap();
    let inicio = Instant::now();
    while inicio.elapsed() < Duration::from_secs(5) {
        assert!(player.ler().unwrap() > 0, "o vídeo parou");
    }
    assert!(camera.vivos.load(Ordering::SeqCst) >= 1, "sem aviso");
    assert_eq!(camera.encerradas.load(Ordering::SeqCst), 0);
    player.pedir("TEARDOWN").unwrap();
    drop(player);
    drop(ponte);
    conferir_encerradas(&camera, 1);
}

// O player que some no meio do vídeo não deixa a sessão presa na câmera (a Yoosee aceita uma só)
#[test]
fn player_que_some_encerra_a_sessao() {
    for sem_describe in [false, true] {
        let camera = Camera {
            sem_describe,
            repete: true,
            pausa: Duration::ZERO,
            ..Default::default()
        };
        let porta = camera.ligar(0);
        for i in 1..=15 {
            let ponte = abrir(porta, sem_describe);
            let mut player = Player::novo(&ponte);
            player.tocar().unwrap();
            // Vídeo chegando; o player some sem ler o resto e sem TEARDOWN
            thread::sleep(Duration::from_millis(5 * i as u64));
            drop(player);
            conferir_encerradas(&camera, i);
        }
    }
}

// O player que atrasa (sem ler por um tempo) continua recebendo o vídeo: a ponte espera, não o
// derruba. No Windows, o socket aceito herdava o "não bloqueante" do ouvinte
#[test]
fn player_atrasado_nao_perde_o_video() {
    for sem_describe in [false, true] {
        let camera = Camera {
            sem_describe,
            repete: true,
            pausa: Duration::ZERO,
            ..Default::default()
        };
        let porta = camera.ligar(0);
        let ponte = abrir(porta, sem_describe);
        let mut player = Player::novo(&ponte);
        player.tocar().unwrap();
        for _ in 0..3 {
            thread::sleep(Duration::from_millis(700));
            // Esvazia o que se acumulou e exige vídeo novo
            let inicio = Instant::now();
            while inicio.elapsed() < Duration::from_millis(300) {
                assert!(player.ler().expect("vídeo") > 0, "a ponte derrubou o player atrasado");
            }
        }
        drop(player);
        conferir_encerradas(&camera, 1);
    }
}

// Sem senha, ou com a errada, a ponte diz o motivo logo, sem insistir na câmera
#[test]
fn senha_que_falta_ou_errada_sai_logo() {
    let camera = Camera {
        com_senha: true,
        ..Default::default()
    };
    let porta = camera.ligar(0);
    for (acesso, motivo) in [("", "pede usuário e senha"), ("admin:errada@", "recusou")] {
        let e = endereco::ler(&format!("rtsp://{acesso}127.0.0.1:{porta}/onvif1")).unwrap();
        let ponte = Ponte::iniciar(e).unwrap();
        let mut player = Player::novo(&ponte);
        let inicio = Instant::now();
        let _ = player.tocar();
        while ponte.falha().is_none() && inicio.elapsed() < Duration::from_secs(4) {
            thread::sleep(Duration::from_millis(50));
        }
        let falha = ponte.falha().expect("a ponte não disse o motivo");
        assert!(falha.contains(motivo), "{falha}");
    }
}
// #endregion
