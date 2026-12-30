//! M5: o Cancelar fecha o socket de verdade (ureq 3), mesmo esperando os cabeçalhos, e não
//! deixa threads para trás. Arquivo próprio: a contagem de threads não sofre com outros testes.

use std::io::Read;
use std::net::TcpListener;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use aura_fetch::modulos::http::envio::{CANCELADO, PRAZO_PADRAO, enviar_cancelavel};
use aura_fetch::modulos::http::montagem::Pedido;

// #region Auxiliares
// Quantas threads o processo tem agora
fn threads() -> usize {
    std::fs::read_dir("/proc/self/task")
        .map(|d| d.count())
        .unwrap_or(0)
}

// Servidor que lê o pedido e nunca responde; avisa quando o cliente fecha o socket
fn servidor_mudo(vezes: usize) -> (u16, mpsc::Receiver<Duration>) {
    let ouvinte = TcpListener::bind("127.0.0.1:0").unwrap();
    let porta = ouvinte.local_addr().unwrap().port();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        for _ in 0..vezes {
            let (mut c, _) = ouvinte.accept().unwrap();
            let tx = tx.clone();
            std::thread::spawn(move || {
                let inicio = Instant::now();
                let mut b = [0u8; 4096];
                // Lê até o cliente fechar (0) ou dar erro: é o socket fechando de verdade
                c.set_read_timeout(Some(Duration::from_secs(20))).unwrap();
                while let Ok(n) = c.read(&mut b) {
                    if n == 0 {
                        break;
                    }
                }
                let _ = tx.send(inicio.elapsed());
            });
        }
    });
    (porta, rx)
}
// #endregion

// #region Testes
#[test]
fn dez_cancelar_fecham_o_socket_e_as_threads_voltam() {
    let (porta, fechados) = servidor_mudo(11);
    let pedido = Pedido {
        metodo: "POST".into(),
        url: format!("http://127.0.0.1:{porta}/mudo"),
        headers: vec![("Content-Type".into(), "application/json".into())],
        corpo: b"{\"a\":1}".to_vec(),
        sem_valor: vec![],
        opcoes: Default::default(),
        cookies: None,
    };
    // Um envio antes da contagem: carrega TLS, DNS e o que for preguiçoso
    let _ = enviar_cancelavel(&pedido, Duration::from_millis(300), &AtomicBool::new(false));
    let _ = fechados.recv_timeout(Duration::from_secs(5));
    std::thread::sleep(Duration::from_millis(300));
    let antes = threads();
    for vez in 1..=10 {
        let cancelar = Arc::new(AtomicBool::new(false));
        let sinal = cancelar.clone();
        let botao = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(200));
            sinal.store(true, Ordering::SeqCst);
        });
        let inicio = Instant::now();
        let r = enviar_cancelavel(&pedido, PRAZO_PADRAO, &cancelar);
        let levou = inicio.elapsed();
        botao.join().unwrap();
        assert_eq!(r.unwrap_err(), CANCELADO, "vez {vez}");
        assert!(levou < Duration::from_secs(1), "vez {vez}: {levou:?}");
        // O servidor vê o socket fechar logo, não no prazo de 30 s
        let aberto = fechados
            .recv_timeout(Duration::from_secs(3))
            .unwrap_or_else(|_| panic!("vez {vez}: o socket continuou aberto"));
        assert!(aberto < Duration::from_secs(2), "vez {vez}: {aberto:?}");
    }
    std::thread::sleep(Duration::from_millis(300));
    let depois = threads();
    assert!(depois <= antes, "threads: {antes} antes, {depois} depois");
}
// #endregion
