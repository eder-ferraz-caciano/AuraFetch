//! A tela do Diagram pelo app sem janela: analisa o próprio código do AuraFetch (Rust), abre
//! uma pasta, filtra e confere o resumo (linguagens, mais usados, ciclos). Com
//! `AURAFETCH_PG_PRINT=<pasta>`, grava os prints.

use aura_fetch::generated::*;
use aylis::headless::Headless;
use aylis::prelude::handles::Handle;
use aylis::prelude::{Key, KeyEvent, Modifiers};

// #region Auxiliares
// O app sem janela na tela do Diagram (Ctrl+1)
fn abrir() -> Headless {
    let mut h = aura_fetch::app_de_teste().expect("app").headless();
    h.resize(1440.0, 900.0);
    h.settle();
    h.press_with(KeyEvent {
        key: Key::Char('1'),
        modifiers: Modifiers {
            ctrl: true,
            ..Default::default()
        },
        ..Default::default()
    });
    h.settle();
    h.advance(0.3);
    let _ = h.render_rgba();
    h.settle();
    h
}

// Grava o print quando pedido
fn print(h: &mut Headless, nome: &str) {
    if let Ok(pasta) = std::env::var("AURAFETCH_PG_PRINT") {
        h.save_png(format!("{pasta}/{nome}.png")).expect("print");
    }
}
// #endregion

// Espera a análise da pasta terminar (o filtro só liga com o projeto pronto)
fn analisar(h: &mut Headless, f: &FrmDiagramComponents, pasta: &str) {
    f.edtCaminho.set_text(&mut h.ui, pasta);
    assert!(h.ui.click(f.btnAbrirCaminho.id()));
    for _ in 0..400 {
        h.settle();
        if f.edtFiltro.enabled(&h.ui) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    h.advance(0.5);
    h.settle();
}

// O grafo à mostra (um por lugar do histórico)
fn grafo_visivel(h: &Headless, f: &FrmDiagramComponents) -> aylis::prelude::ComponentId {
    let visiveis: Vec<_> =
        h.ui.children(f.pnlGrafos.id())
            .iter()
            .copied()
            .filter(|&id| h.ui.class_name(id) == Some("NodeGraph"))
            .filter(|&id| {
                h.ui.get_prop(id, "visible")
                    .ok()
                    .and_then(|v| v.to_bool().ok())
                    .unwrap_or(false)
            })
            .collect();
    assert_eq!(visiveis.len(), 1, "um grafo visível por vez");
    visiveis[0]
}

// O enquadramento deixa a coluna da esquerda fora dos botões de zoom (x de 12 a 42)
fn esquerda_livre(h: &Headless, grafo: aylis::prelude::ComponentId) {
    let g =
        h.ui.get::<aylis::controls::NodeGraph>(grafo)
            .expect("grafo");
    let esquerda = g
        .nodes()
        .iter()
        .map(|n| g.to_view(n.position).x)
        .fold(f32::MAX, f32::min);
    assert!(
        esquerda >= 50.0,
        "o nó mais à esquerda começa em x = {esquerda}"
    );
}

// O zoom do grafo
fn zoom(h: &Headless, id: aylis::prelude::ComponentId) -> f32 {
    h.ui.get::<aylis::controls::NodeGraph>(id)
        .expect("grafo")
        .zoom()
}

// Clique num nó (o evento que o NodeGraph dispara)
fn clicar_no(h: &mut Headless, grafo: aylis::prelude::ComponentId, no: &str) {
    h.ui.fire(
        grafo,
        "on_node_click",
        &aylis::prelude::EventArgs::Text(no.into()),
    );
    h.settle();
    h.advance(0.2);
    h.settle();
}

// Tecla com Alt
fn alt(h: &mut Headless, key: Key) {
    h.press_with(KeyEvent {
        key,
        modifiers: Modifiers {
            alt: true,
            ..Default::default()
        },
        ..Default::default()
    });
    h.settle();
}

// #region Testes
#[test]
fn analisa_o_proprio_codigo() {
    let mut h = abrir();
    let f = FrmDiagram::components(&h.ui).expect("diagram");
    analisar(&mut h, &f, concat!(env!("CARGO_MANIFEST_DIR"), "/src"));
    let resumo = f.memDetalhes.text(&h.ui);
    assert!(resumo.contains("Linguagens: Rust"), "{resumo}");
    assert!(resumo.contains("Mais usados (fan-in)"));
    assert!(resumo.contains("Ciclos de dependência"));
    print(&mut h, "diagram-visao-geral");

    esquerda_livre(&h, f.grfDiagrama.id());

    // Filtro na visão geral: só as pastas com "banco"
    f.edtFiltro.set_text(&mut h.ui, "banco");
    h.settle();
    assert!(
        f.lblDetalhes.text(&h.ui).starts_with("Filtro:"),
        "{}",
        f.lblDetalhes.text(&h.ui)
    );
    print(&mut h, "diagram-filtro");
    f.edtFiltro.set_text(&mut h.ui, "");
    h.settle();
}
#[test]
fn desce_tres_niveis_e_volta_ate_a_raiz() {
    let mut h = abrir();
    let f = FrmDiagram::components(&h.ui).expect("diagram");
    analisar(&mut h, &f, concat!(env!("CARGO_MANIFEST_DIR"), "/src"));
    let raiz = grafo_visivel(&h, &f);
    assert_eq!(raiz, f.grfDiagrama.id());
    assert!(!f.btnVoltar.enabled(&h.ui) && !f.btnAvancar.enabled(&h.ui));

    // Zoom na raiz (roda do mouse sobre o grafo)
    let r = h.ui.absolute_rect(raiz).expect("área");
    let centro = aylis::prelude::PointF::new(r.x + r.width / 2.0, r.y + r.height / 2.0);
    let janela = h.form().expect("janela");
    let zoom_inicial = zoom(&h, raiz);
    for _ in 0..3 {
        h.ui.wheel(
            janela,
            aylis::prelude::WheelEvent {
                position: centro,
                delta: aylis::prelude::PointF::new(0.0, 120.0),
                ..Default::default()
            },
        );
    }
    h.settle();
    let zoom_raiz = zoom(&h, raiz);
    assert!(
        zoom_raiz > zoom_inicial * 1.2,
        "a roda aproximou: {zoom_inicial} → {zoom_raiz}"
    );

    // Desce: pasta › arquivo › outro arquivo
    clicar_no(&mut h, raiz, "pasta:modulos/diagram");
    let pasta = grafo_visivel(&h, &f);
    assert_ne!(pasta, raiz);
    assert_eq!(f.lblDetalhes.text(&h.ui), "Pasta");
    esquerda_livre(&h, pasta);
    clicar_no(&mut h, pasta, "arquivo:modulos/diagram/grafo.rs");
    let arquivo = grafo_visivel(&h, &f);
    esquerda_livre(&h, arquivo);
    assert!(
        f.memDetalhes
            .text(&h.ui)
            .starts_with("Arquivo: modulos/diagram/grafo.rs")
    );
    clicar_no(&mut h, arquivo, "arquivo:modulos/diagram/analise.rs");
    assert!(
        f.memDetalhes
            .text(&h.ui)
            .starts_with("Arquivo: modulos/diagram/analise.rs")
    );
    assert!(f.btnVoltar.enabled(&h.ui) && !f.btnAvancar.enabled(&h.ui));
    // A trilha: src › modulos/diagram/ › analise.rs
    let trilha: Vec<String> =
        h.ui.children(f.pnlTrilha.id())
            .iter()
            .filter(|&&id| h.ui.class_name(id) == Some("Button"))
            .filter_map(|&id| {
                h.ui.get_prop(id, "text")
                    .ok()
                    .and_then(|v| v.to_str().ok().map(|s| s.to_string()))
            })
            .collect();
    assert_eq!(trilha, ["src", "modulos/diagram/", "analise.rs"]);
    print(&mut h, "diagram-nivel-3");

    // Volta: botão, Alt+← e o botão "voltar" do mouse
    assert!(h.ui.click(f.btnVoltar.id()));
    h.settle();
    assert_eq!(grafo_visivel(&h, &f), arquivo);
    alt(&mut h, Key::Left);
    assert_eq!(grafo_visivel(&h, &f), pasta);
    assert!(h.ui.navigate(janela, false));
    h.settle();
    assert_eq!(grafo_visivel(&h, &f), raiz);
    assert_eq!(zoom(&h, raiz), zoom_raiz, "o zoom da raiz voltou igual");
    assert!(f.memDetalhes.text(&h.ui).starts_with("Projeto: src"));
    assert!(!f.btnVoltar.enabled(&h.ui) && f.btnAvancar.enabled(&h.ui));
    print(&mut h, "diagram-de-volta");

    // Avança com Alt+→ (o mesmo grafo da pasta) e pula para a raiz pela trilha
    alt(&mut h, Key::Right);
    assert_eq!(grafo_visivel(&h, &f), pasta);
    h.press(Key::Backspace);
    h.settle();
    assert_eq!(
        grafo_visivel(&h, &f),
        raiz,
        "Backspace volta fora dos campos de texto"
    );
}

// O que o Diagram diz pelo MCP de QA (qa_nos), lido direto do form
fn qa_nos(h: &mut Headless) -> serde_json::Value {
    let id = h.ui.find_path("frmDiagram").expect("form");
    let saida = std::rc::Rc::new(std::cell::RefCell::new(serde_json::Value::Null));
    let guarda = saida.clone();
    assert!(
        h.ui.with_form::<FrmDiagram>(id, move |form, ui| *guarda.borrow_mut() = form.qa_nos(ui))
    );
    let v = saida.borrow().clone();
    v
}

// Uma tecla sem modificador
fn tecla(h: &mut Headless, key: Key) {
    h.press(key);
    h.settle();
    h.advance(0.2);
    h.settle();
}

// Anda com as setas até o nó e abre com Enter (só teclado)
fn abrir_pelo_teclado(h: &mut Headless, no: &str) {
    tecla(h, Key::Home);
    for _ in 0..400 {
        if qa_nos(h)["selecionado"] == no {
            tecla(h, Key::Enter);
            return;
        }
        tecla(h, Key::Down);
    }
    panic!("o nó {no} não foi alcançado pelas setas: {}", qa_nos(h));
}

// O nó está no centro do grafo: um clique de verdade no centro da área abre esse nó (o hit
// test do próprio NodeGraph); volta em seguida
fn no_no_centro(h: &mut Headless, grafo: aylis::prelude::ComponentId, no: &str) -> bool {
    let r = h.ui.absolute_rect(grafo).expect("área");
    let antes = qa_nos(h)["local"].clone();
    h.click_at(r.x + r.width / 2.0, r.y + r.height / 2.0);
    h.settle();
    h.advance(0.2);
    h.settle();
    let local = qa_nos(h)["local"].clone();
    if local != antes {
        tecla(h, Key::Backspace);
    }
    local == no
}

#[test]
fn tres_niveis_pelo_teclado_e_pelo_mcp_de_qa() {
    let mut h = abrir();
    let f = FrmDiagram::components(&h.ui).expect("diagram");
    analisar(&mut h, &f, concat!(env!("CARGO_MANIFEST_DIR"), "/src"));
    let raiz = grafo_visivel(&h, &f);
    assert_eq!(
        h.ui.focused(h.ui.root_of(raiz)),
        Some(raiz),
        "o foco começa no grafo"
    );
    assert_eq!(qa_nos(&mut h)["local"], "geral");

    // As setas selecionam e o detalhe diz qual nó é
    tecla(&mut h, Key::Down);
    let primeiro = qa_nos(&mut h)["selecionado"]
        .as_str()
        .expect("selecionou")
        .to_string();
    assert!(
        f.lblDetalhes.text(&h.ui).starts_with("Nó 1 de "),
        "{}",
        f.lblDetalhes.text(&h.ui)
    );
    let detalhe = f.memDetalhes.text(&h.ui);
    assert!(
        detalhe.starts_with("Pasta") || detalhe.contains(primeiro.trim_start_matches("pasta:")),
        "o painel acompanha a seleção: {primeiro} → {detalhe}"
    );
    tecla(&mut h, Key::Down);
    assert_ne!(
        f.memDetalhes.text(&h.ui),
        detalhe,
        "outro nó, outro detalhe"
    );
    tecla(&mut h, Key::Up);
    tecla(&mut h, Key::Down);
    assert_ne!(qa_nos(&mut h)["selecionado"], primeiro.as_str());
    tecla(&mut h, Key::Up);
    assert_eq!(qa_nos(&mut h)["selecionado"], primeiro.as_str());

    // A seta leva a vista até o nó: o último (End) fica no centro do grafo
    tecla(&mut h, Key::End);
    let ultimo = qa_nos(&mut h)["selecionado"].as_str().unwrap().to_string();
    assert!(
        no_no_centro(&mut h, raiz, &ultimo),
        "a vista não foi até {ultimo}"
    );
    tecla(&mut h, Key::Home);
    let primeiro_no = qa_nos(&mut h)["selecionado"].as_str().unwrap().to_string();
    assert!(
        no_no_centro(&mut h, raiz, &primeiro_no),
        "a vista não voltou até {primeiro_no}"
    );

    // Desce 3 níveis só com setas e Enter: pasta › arquivo › outro arquivo
    abrir_pelo_teclado(&mut h, "pasta:modulos/diagram");
    assert_eq!(qa_nos(&mut h)["local"], "pasta:modulos/diagram");
    abrir_pelo_teclado(&mut h, "arquivo:modulos/diagram/grafo.rs");
    assert_eq!(qa_nos(&mut h)["local"], "arquivo:modulos/diagram/grafo.rs");
    abrir_pelo_teclado(&mut h, "arquivo:modulos/diagram/analise.rs");
    assert_eq!(
        qa_nos(&mut h)["local"],
        "arquivo:modulos/diagram/analise.rs"
    );
    assert_eq!(qa_nos(&mut h)["pode_avancar"], false);

    // Backspace volta até a raiz (e na raiz não apaga o nó selecionado)
    for esperado in [
        "arquivo:modulos/diagram/grafo.rs",
        "pasta:modulos/diagram",
        "geral",
    ] {
        tecla(&mut h, Key::Backspace);
        assert_eq!(qa_nos(&mut h)["local"], esperado);
    }
    tecla(&mut h, Key::Down);
    let antes = qa_nos(&mut h)["nos"].as_array().unwrap().len();
    tecla(&mut h, Key::Backspace);
    tecla(&mut h, Key::Delete);
    assert_eq!(
        qa_nos(&mut h)["nos"].as_array().unwrap().len(),
        antes,
        "Backspace e Delete não apagam nó"
    );
    assert_eq!(qa_nos(&mut h)["pode_voltar"], false);

    // Alt+→ avança os 3 de novo
    for esperado in [
        "pasta:modulos/diagram",
        "arquivo:modulos/diagram/grafo.rs",
        "arquivo:modulos/diagram/analise.rs",
    ] {
        alt(&mut h, Key::Right);
        assert_eq!(qa_nos(&mut h)["local"], esperado);
    }

    // As ferramentas do MCP: qa_abrir_no abre pelo id (a raiz pela trilha antes)
    assert!(h.ui.click(f.btnVisaoGeral.id()));
    h.settle();
    let p = FrmPrincipal::components(&h.ui).expect("principal");
    let args = aylis::prelude::EventArgs::Text(r#"{"id":"pasta:modulos/diagram"}"#.into());
    h.ui.fire(p.mcpQaAbrirNo.id(), "on_execute", &args);
    h.settle();
    assert_eq!(qa_nos(&mut h)["local"], "pasta:modulos/diagram");
    h.ui.fire(
        p.mcpQaNos.id(),
        "on_execute",
        &aylis::prelude::EventArgs::Text("{}".into()),
    );
    h.settle();
}

#[test]
fn filtro_sem_resultado_mostra_o_estado_vazio() {
    let mut h = abrir();
    let f = FrmDiagram::components(&h.ui).expect("diagram");
    analisar(&mut h, &f, concat!(env!("CARGO_MANIFEST_DIR"), "/src"));
    f.edtFiltro.set_text(&mut h.ui, "zzzz");
    h.ui.fire(
        f.edtFiltro.id(),
        "on_change",
        &aylis::prelude::EventArgs::Text("zzzz".into()),
    );
    h.settle();
    assert!(
        f.estFiltroVazio.visible(&h.ui),
        "o canvas não fica em branco"
    );
    assert!(
        f.pnlGrafos.visible(&h.ui) && f.pnlTrilha.visible(&h.ui),
        "a trilha continua à mostra"
    );
    assert!(
        !f.btnPng.enabled(&h.ui) && !f.btnSvg.enabled(&h.ui),
        "sem nós, sem exportar"
    );
    // O botão Limpar filtro do estado vazio
    h.ui.fire(
        f.estFiltroVazio.id(),
        "on_action",
        &aylis::prelude::EventArgs::None,
    );
    h.settle();
    assert_eq!(f.edtFiltro.text(&h.ui), "");
    assert!(!f.estFiltroVazio.visible(&h.ui) && f.grfDiagrama.visible(&h.ui));
    assert!(f.btnPng.enabled(&h.ui));
}
// #endregion

#[cfg(test)]
mod erros_nao_apagam_o_projeto {
    use super::*;

    // Abre o src e desce até um arquivo: Voltar fica habilitado
    fn aberto_e_navegado() -> (Headless, FrmDiagramComponents, aylis::prelude::ComponentId) {
        let mut h = abrir();
        let f = FrmDiagram::components(&h.ui).expect("tela");
        analisar(&mut h, &f, concat!(env!("CARGO_MANIFEST_DIR"), "/src"));
        let raiz = grafo_visivel(&h, &f);
        clicar_no(&mut h, raiz, "pasta:modulos/diagram");
        let pasta = grafo_visivel(&h, &f);
        clicar_no(&mut h, pasta, "arquivo:modulos/diagram/grafo.rs");
        assert!(f.btnVoltar.enabled(&h.ui));
        let atual = grafo_visivel(&h, &f);
        (h, f, atual)
    }

    // O mapa, o lugar e o histórico continuam
    fn continua(
        h: &Headless,
        f: &FrmDiagramComponents,
        grafo: aylis::prelude::ComponentId,
        caso: &str,
    ) {
        assert!(
            f.pnlGrafos.visible(&h.ui) && !f.estVazio.visible(&h.ui),
            "{caso}: o mapa sumiu"
        );
        assert_eq!(grafo_visivel(h, f), grafo, "{caso}: mudou de lugar");
        assert!(f.btnVoltar.enabled(&h.ui), "{caso}: perdeu o histórico");
        let rotulo = f.lblPasta.text(&h.ui);
        assert!(
            rotulo.starts_with('✖') && rotulo.contains("continua aberto"),
            "{caso}: {rotulo}"
        );
    }

    #[test]
    fn caminho_errado_vazio_ou_em_branco_mantem_o_mapa() {
        let (mut h, f, grafo) = aberto_e_navegado();
        let vazia =
            std::env::temp_dir().join(format!("aurafetch-diagram-vazia-{}", std::process::id()));
        std::fs::create_dir_all(&vazia).unwrap();
        for (caso, caminho) in [
            ("inexistente", "/nao/existe".to_string()),
            ("em branco", "   ".into()),
            ("vazia", vazia.to_string_lossy().into_owned()),
        ] {
            f.edtCaminho.set_text(&mut h.ui, caminho);
            assert!(h.ui.click(f.btnAbrirCaminho.id()));
            for _ in 0..100 {
                h.settle();
                if !f.btnCancelar.visible(&h.ui) {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(30));
            }
            h.settle();
            continua(&h, &f, grafo, caso);
        }
        let _ = std::fs::remove_dir(&vazia);
        // E o histórico ainda funciona
        assert!(h.ui.click(f.btnVoltar.id()));
        h.settle();
        assert_ne!(grafo_visivel(&h, &f), grafo);
    }

    #[test]
    fn cancelar_mantem_o_mapa_anterior() {
        let (mut h, f, grafo) = aberto_e_navegado();
        f.edtCaminho.set_text(&mut h.ui, env!("CARGO_MANIFEST_DIR"));
        assert!(h.ui.click(f.btnAbrirCaminho.id()));
        assert!(f.btnCancelar.visible(&h.ui));
        assert!(h.ui.click(f.btnCancelar.id()));
        std::thread::sleep(std::time::Duration::from_millis(300));
        h.settle();
        continua(&h, &f, grafo, "cancelar");
    }

    #[test]
    fn o_filtro_e_da_tela_e_vale_ao_voltar_e_avancar() {
        let (mut h, f, arquivo) = aberto_e_navegado();
        f.edtFiltro.set_text(&mut h.ui, "analise");
        h.ui.fire(
            f.edtFiltro.id(),
            "on_change",
            &aylis::prelude::EventArgs::Text("analise".into()),
        );
        h.settle();
        assert!(h.ui.click(f.btnVoltar.id()));
        h.settle();
        assert_eq!(
            f.edtFiltro.text(&h.ui),
            "analise",
            "o filtro continua ao voltar"
        );
        let pasta = grafo_visivel(&h, &f);
        let nos =
            h.ui.get::<aylis::controls::NodeGraph>(pasta)
                .unwrap()
                .nodes()
                .len();
        assert!(
            nos >= 1 && f.lblDetalhes.text(&h.ui).starts_with("Filtro:"),
            "o filtro foi aplicado na pasta: {}",
            f.lblDetalhes.text(&h.ui)
        );
        alt(&mut h, Key::Right);
        assert_eq!(grafo_visivel(&h, &f), arquivo);
        assert_eq!(f.edtFiltro.text(&h.ui), "analise");
    }
}
