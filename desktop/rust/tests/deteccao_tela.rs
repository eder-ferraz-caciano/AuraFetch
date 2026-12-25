//! A aba Detecção da tela RTSP com o modelo minúsculo (sem câmera e sem o YOLOX): ligar abre
//! o modelo, o quadro sintético vira uma caixa desenhada sobre o player, o status mostra
//! objetos, ms e análises por segundo, e o alerta grava o evento com miniatura.

use std::time::{Duration, Instant};

use aura_fetch::generated::*;
use aura_fetch::modulos::deteccao::{eventos, modelo, onnx_teste};
use aura_fetch::modulos::rtsp::quadros;
use aylis::headless::Headless;
use aylis::media::Frame;
use aylis::prelude::handles::Handle;
use aylis::prelude::{Key, KeyEvent, Modifiers, PropValue};

// #region Auxiliares
// O texto de uma propriedade
fn texto(h: &Headless, id: aylis::prelude::ComponentId) -> String {
    match h.ui.get_prop(id, "text") {
        Ok(PropValue::String(t)) => t,
        outro => panic!("text: {outro:?}"),
    }
}

// Um quadro 640×640 cinza-claro com um vulto escuro onde o modelo "acha" a pessoa
fn quadro() -> Frame {
    let lado = 640u32;
    let mut rgba = vec![0u8; (lado * lado * 4) as usize];
    for y in 0..lado {
        for x in 0..lado {
            let i = ((y * lado + x) * 4) as usize;
            let vulto = (230..330).contains(&x) && (300..430).contains(&y);
            let v = if vulto { 70 } else { 215 };
            rgba[i..i + 4].copy_from_slice(&[v, v, v + 10, 255]);
        }
    }
    Frame::rgba(lado, lado, rgba, 0.0)
}
// #endregion

// #region Teste
#[test]
fn deteccao_na_tela_com_modelo_minusculo() {
    let mut h = aura_fetch::app_de_teste().expect("app").headless();
    // O app de teste tem a pasta de dados própria: o modelo vai nela
    let arquivo = modelo::caminho().unwrap();
    onnx_teste::gravar(&arquivo, 64).unwrap();
    // O minúsculo não é o YOLOX do release: o teste diz ao app qual hash aceitar
    modelo::aceitar_modelo_de_teste(&modelo::conferir_hash(&arquivo, "").unwrap());
    h.resize(1280.0, 800.0);
    h.settle();
    h.press_with(KeyEvent {
        key: Key::Char('3'),
        modifiers: Modifiers {
            ctrl: true,
            ..Default::default()
        },
        ..Default::default()
    });
    h.settle();
    h.advance(0.3);
    let _ = h.render_rgba();
    let f = FrmRtsp::components(&h.ui).expect("rtsp");
    // O player à mostra (sem câmera, o estado vazio cobriria) e a aba Detecção
    f.estVazio.set_visible(&mut h.ui, false);
    f.pnlVideo.set_visible(&mut h.ui, true);
    f.tabLateral.set_tab_index(&mut h.ui, 1);
    h.settle();
    quadros::guardar(&quadro());
    assert!(h.ui.click(f.chkDetectar.id()));

    // Até o status dizer o que achou (o modelo abre fora da tela)
    let inicio = Instant::now();
    let mut status = String::new();
    while inicio.elapsed() < Duration::from_secs(15) {
        quadros::guardar(&quadro());
        h.advance(0.2);
        status = texto(&h, f.lblDetStatus.id());
        if status.starts_with('✔') && !eventos::listar(&eventos::pasta().unwrap()).is_empty() {
            break;
        }
    }
    assert!(status.starts_with("✔ 1 objeto"), "{status}");
    assert!(status.contains("ms por quadro"), "{status}");
    // O alerta (histerese de 2 quadros) gravou o evento com miniatura
    let gravados = eventos::listar(&eventos::pasta().unwrap());
    assert!(!gravados.is_empty(), "nenhum evento; status: {status}");

    let _ = h.render_rgba();
    if let Ok(pasta) = std::env::var("AURAFETCH_FOTOS") {
        std::fs::create_dir_all(&pasta).unwrap();
        h.save_png(std::path::Path::new(&pasta).join("deteccao-minusculo.png"))
            .expect("png");
    }
    assert!(h.ui.click(f.chkDetectar.id()));
    h.advance(0.3);
    quadros::esquecer();
}
// #endregion
