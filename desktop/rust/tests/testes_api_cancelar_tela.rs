//! QA r3 (A3): o Cancelar da tela desiste do pedido, pula o resto e roda a limpeza (depois),
//! como o Ctrl+C da linha de comando; o 2º clique para sem a limpeza.

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use aura_fetch::generated::FrmTestesApi;
use aylis::prelude::EventArgs;
use aylis::prelude::handles::Handle;

// #region Auxiliares
// Servidor: /lento demora 5 s; guarda "MÉTODO caminho" de cada pedido
fn servidor() -> (u16, Arc<Mutex<Vec<String>>>) {
    let ouvinte = TcpListener::bind("127.0.0.1:0").unwrap();
    let porta = ouvinte.local_addr().unwrap().port();
    let pedidos = Arc::new(Mutex::new(Vec::new()));
    let p2 = pedidos.clone();
    std::thread::spawn(move || {
        for conexao in ouvinte.incoming().flatten() {
            let p3 = p2.clone();
            std::thread::spawn(move || {
                let mut leitor = BufReader::new(conexao.try_clone().unwrap());
                let mut primeira = String::new();
                leitor.read_line(&mut primeira).ok();
                loop {
                    let mut l = String::new();
                    if leitor.read_line(&mut l).unwrap_or(0) == 0 || l == "\r\n" {
                        break;
                    }
                }
                let partes: Vec<&str> = primeira.split_whitespace().collect();
                let pedido = format!(
                    "{} {}",
                    partes.first().unwrap_or(&""),
                    partes.get(1).unwrap_or(&"")
                );
                p3.lock().unwrap().push(pedido.clone());
                if pedido.contains("/lento") {
                    std::thread::sleep(Duration::from_secs(5));
                }
                let mut c = conexao;
                write!(
                    c,
                    "HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{{}}"
                )
                .ok();
            });
        }
    });
    (porta, pedidos)
}

// Avança o relógio até a condição valer (até 15 s)
fn esperar(
    h: &mut aylis::headless::Headless,
    mut ok: impl FnMut(&aylis::headless::Headless) -> bool,
) {
    let inicio = Instant::now();
    while !ok(h) {
        assert!(inicio.elapsed() < Duration::from_secs(15), "tempo esgotado");
        h.advance(0.05);
        std::thread::sleep(Duration::from_millis(20));
    }
}
// #endregion

// #region Teste
// Cancelar durante o 1º caso lento: o 2º é pulado e o DELETE da limpeza chega ao servidor
#[test]
fn cancelar_roda_a_limpeza() {
    let (porta, pedidos) = servidor();
    let dir = std::env::temp_dir().join(format!("af-cancelar-tela-{}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    std::fs::create_dir_all(dir.join("suites")).unwrap();
    // SAFETY: este binário de teste tem um só teste
    unsafe { std::env::set_var("AURAFETCH_DADOS", dir.join("dados")) };
    std::fs::write(
        dir.join("suites/lento.yaml"),
        format!(
            "nome: Lento\ncasos:\n  - nome: L1\n    pedido: {{ url: \"http://127.0.0.1:{porta}/lento/1\" }}\n  - nome: L2\n    pedido: {{ url: \"http://127.0.0.1:{porta}/lento/2\" }}\ndepois:\n  - nome: Limpa\n    pedido: {{ metodo: DELETE, url: \"http://127.0.0.1:{porta}/limpeza\" }}\n"
        ),
    )
    .unwrap();
    let mut app = aura_fetch::app_de_teste().expect("app");
    FrmTestesApi::create(&mut app.ui).expect("tela");
    let mut h = app.headless();
    h.resize(1280.0, 800.0);
    h.settle();
    let f = FrmTestesApi::components(&h.ui).expect("tela");
    h.ui.fire(
        f.dlgPasta.id(),
        "on_select",
        &EventArgs::List(vec![dir.join("suites").display().to_string()]),
    );
    h.settle();
    // O botão diz qual suíte roda (QA r3)
    assert_eq!(f.btnRodarSuite.text(&h.ui), "Rodar \"Lento\"");
    h.ui.click(f.btnRodarTudo.id());
    h.settle();
    assert!(
        f.memDetalhe.text(&h.ui).is_empty(),
        "o resultado anterior sai da tela"
    );
    let p = pedidos.clone();
    esperar(&mut h, move |_| {
        p.lock().unwrap().iter().any(|x| x.contains("/lento/1"))
    });
    let clique = Instant::now();
    h.ui.click(f.btnCancelar.id());
    // QA r5: um 2º clique no mesmo instante (clique duplo) não pula a limpeza
    h.ui.click(f.btnCancelar.id());
    h.settle();
    assert!(f.lblResumo.text(&h.ui).contains("a limpeza (depois) roda"));
    esperar(&mut h, |h| {
        !f.btnCancelar.enabled(&h.ui) && f.lblResumo.text(&h.ui).contains("casos")
    });
    assert!(
        clique.elapsed() < Duration::from_secs(3),
        "não esperou o /lento: {:?}",
        clique.elapsed()
    );
    let lista = pedidos.lock().unwrap().clone();
    assert!(
        lista.contains(&"DELETE /limpeza".to_string()),
        "a limpeza chegou: {lista:?}"
    );
    assert!(
        !lista.iter().any(|x| x.contains("/lento/2")),
        "o L2 não começou: {lista:?}"
    );
    let detalhe = f.memDetalhe.text(&h.ui) + &f.lblResumo.text(&h.ui);
    assert!(
        detalhe.contains("cancelada") || detalhe.contains("pulado"),
        "{detalhe}"
    );
    std::fs::remove_dir_all(&dir).ok();
}
// #endregion
