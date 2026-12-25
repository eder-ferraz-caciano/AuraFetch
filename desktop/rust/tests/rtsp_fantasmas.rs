//! RTSP (N3 da QA): nada escreve no diagnóstico nem mexe no PTZ sem uma ação do usuário, e
//! Parar durante o "Conectando…" cancela de verdade (o vídeo não volta sozinho).

use aura_fetch::generated::*;
use aylis::prelude::handles::Handle;
use aylis::prelude::{EventArgs, PointerEvent, PropValue};

// #region Auxiliares
// O texto de um componente
fn texto(h: &aylis::headless::Headless, id: aylis::prelude::ComponentId) -> String {
    match h.ui.get_prop(id, "text").unwrap() {
        PropValue::String(t) => t,
        outro => panic!("{outro:?}"),
    }
}

// Espera em tempo real (as threads de segundo plano são de verdade)
fn esperar(h: &mut aylis::headless::Headless, segundos: f64) {
    for _ in 0..(segundos * 10.0) as usize {
        std::thread::sleep(std::time::Duration::from_millis(100));
        h.advance(0.1);
    }
}
// #endregion

// #region Testes
// Soltar uma seta sem ter apertado, e apertar com as setas desligadas: nenhum comando
#[test]
fn seta_sem_aperto_nao_faz_nada() {
    let mut app = aura_fetch::app_de_teste().expect("app");
    FrmRtsp::create(&mut app.ui).expect("rtsp");
    let mut h = app.headless();
    h.resize(1280.0, 800.0);
    h.settle();
    let f = FrmRtsp::components(&h.ui).expect("rtsp");
    f.edtUrl.set_text(&mut h.ui, "rtsp://192.0.2.10:554/onvif1");
    h.settle();
    f.memDiagnostico.set_text(&mut h.ui, "marca");
    let evento = EventArgs::Pointer(PointerEvent::default());
    // O ponteiro chega já apertado e solta na seta: antes mandava parar ("Informe a porta")
    h.ui.fire(f.btnPtzCima.id(), "on_pointer_up", &evento);
    h.settle();
    assert_eq!(texto(&h, f.memDiagnostico.id()), "marca");
    // Setas desligadas (PTZ não conferido): apertar não move nem avisa
    h.ui.fire(f.btnPtzCima.id(), "on_pointer_down", &evento);
    h.ui.fire(f.btnPtzCima.id(), "on_pointer_up", &evento);
    h.ui.click(f.btnPtzParar.id());
    h.settle();
    assert_eq!(texto(&h, f.memDiagnostico.id()), "marca");
}

// Parar no "Conectando…": o botão já é Parar e o resultado da conexão é descartado
#[test]
fn parar_ao_conectar_nao_volta_sozinho() {
    let mut app = aura_fetch::app_de_teste().expect("app");
    FrmRtsp::create(&mut app.ui).expect("rtsp");
    let mut h = app.headless();
    h.resize(1280.0, 800.0);
    h.settle();
    let f = FrmRtsp::components(&h.ui).expect("rtsp");
    // 192.0.2.10 (TEST-NET) não responde: a conexão demora até o prazo
    f.edtUrl.set_text(&mut h.ui, "rtsp://192.0.2.10:554/onvif1");
    h.settle();
    assert!(h.ui.click(f.btnAoVivo.id()));
    h.settle();
    assert!(texto(&h, f.memDiagnostico.id()).starts_with("Conectando"));
    assert_eq!(texto(&h, f.btnAoVivo.id()), "Parar");
    assert!(f.btnAoVivo.enabled(&h.ui));
    assert!(h.ui.click(f.btnAoVivo.id()));
    h.settle();
    assert_eq!(texto(&h, f.memDiagnostico.id()), "Vídeo parado.");
    assert_eq!(texto(&h, f.btnAoVivo.id()), "Ver ao vivo");
    // O resultado da conexão chega depois e não escreve nem abre nada
    esperar(&mut h, 8.0);
    assert_eq!(texto(&h, f.memDiagnostico.id()), "Vídeo parado.");
    assert_eq!(texto(&h, f.btnAoVivo.id()), "Ver ao vivo");
}

// Um Testar lento não escreve por cima de uma ação feita depois dele
#[test]
fn testar_antigo_nao_escreve_por_cima() {
    let mut app = aura_fetch::app_de_teste().expect("app");
    FrmRtsp::create(&mut app.ui).expect("rtsp");
    let mut h = app.headless();
    h.resize(1280.0, 800.0);
    h.settle();
    let f = FrmRtsp::components(&h.ui).expect("rtsp");
    f.edtUrl.set_text(&mut h.ui, "rtsp://192.0.2.10:554/onvif1");
    h.settle();
    assert!(h.ui.click(f.btnTestar.id()));
    h.settle();
    // Outra ação: Ver ao vivo e Parar
    assert!(h.ui.click(f.btnAoVivo.id()));
    h.settle();
    assert!(h.ui.click(f.btnAoVivo.id()));
    h.settle();
    // Espera o Testar terminar (até 60 s): o resultado dele chega e não aparece
    for _ in 0..60 {
        esperar(&mut h, 1.0);
        if f.btnTestar.enabled(&h.ui) {
            break;
        }
    }
    assert!(f.btnTestar.enabled(&h.ui), "o Testar não terminou em 60 s");
    h.settle();
    assert_eq!(texto(&h, f.memDiagnostico.id()), "Vídeo parado.");
}
// #endregion
