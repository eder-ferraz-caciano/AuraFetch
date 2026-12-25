//! Os relatórios de uma execução: texto para o terminal (com cores ANSI opcionais), HTML
//! autocontido (abre em qualquer navegador, sem rede) e JUnit XML (para o CI).

use std::fmt::Write;

use super::execucao::{Execucao, ResultadoCaso};

// #region Texto (terminal)
// O resumo para o terminal: uma linha por caso, as falhas com esperado × obtido e o diff
pub fn texto(e: &Execucao, cores: bool) -> String {
    let (verde, vermelho, amarelo, cinza, fim) = if cores {
        ("\x1b[32m", "\x1b[31m", "\x1b[33m", "\x1b[90m", "\x1b[0m")
    } else {
        ("", "", "", "", "")
    };
    let mut s = String::new();
    for suite in &e.suites {
        let _ = writeln!(s, "\n{} {cinza}({} ms){fim}", suite.nome, suite.duracao_ms);
        if let Some(erro) = &suite.erro {
            let _ = writeln!(s, "  {vermelho}✗ a suíte não rodou: {erro}{fim}");
        }
        for aviso in &suite.avisos {
            let _ = writeln!(s, "  {amarelo}⚠ {aviso}{fim}");
        }
        for c in &suite.casos {
            let fase = match c.fase.as_str() {
                "antes" => "[antes] ",
                "depois" => "[depois] ",
                _ => "",
            };
            if let Some(motivo) = &c.pulado {
                let _ = writeln!(s, "  {amarelo}○ {fase}{} — pulado: {motivo}{fim}", c.nome);
                continue;
            }
            let marca = if c.passou {
                format!("{verde}✓")
            } else {
                format!("{vermelho}✗")
            };
            let _ = writeln!(
                s,
                "  {marca} {fase}{}{fim} {cinza}({} ms){fim}",
                c.nome, c.duracao_ms
            );
            if let Some(erro) = &c.erro {
                let _ = writeln!(s, "      {vermelho}{erro}{fim}");
            }
            // Snapshot gravado agora passa, mas avisa: o primeiro run não conferiu nada
            for v in c
                .verificacoes
                .iter()
                .filter(|v| v.passou && v.descricao == "snapshot" && v.esperado == "gravar")
            {
                let _ = writeln!(
                    s,
                    "      {amarelo}⚠ snapshot {} — confira o arquivo e faça commit dele{fim}",
                    v.obtido
                );
            }
            for v in c.verificacoes.iter().filter(|v| !v.passou) {
                let _ = writeln!(
                    s,
                    "      {vermelho}{}: esperado {}, obtido {}{fim}",
                    v.descricao, v.esperado, v.obtido
                );
                for l in v.diff.iter().take(40) {
                    let cor = if l.starts_with('-') {
                        vermelho
                    } else if l.starts_with('+') {
                        verde
                    } else {
                        cinza
                    };
                    let _ = writeln!(s, "        {cor}{l}{fim}");
                }
            }
        }
    }
    let t = e.totais();
    let cor = if e.passou() { verde } else { vermelho };
    let _ = writeln!(
        s,
        "\n{cor}{} de {} casos passaram{}{}{fim} · {} de {} asserções ok · {:.1} s{}",
        t.passaram,
        t.casos,
        if t.falharam > 0 {
            format!(", {} falharam", t.falharam)
        } else {
            String::new()
        },
        if t.pulados > 0 {
            format!(", {} pulados", t.pulados)
        } else {
            String::new()
        } + &if t.preparo_falhas > 0 {
            format!(", {} de preparo/limpeza falharam", t.preparo_falhas)
        } else {
            String::new()
        },
        t.verificacoes - t.verificacoes_falhas,
        t.verificacoes,
        e.duracao_ms as f64 / 1000.0,
        if e.cancelada { " · cancelada" } else { "" }
    );
    s
}
// #endregion

// #region HTML
// Um HTML autocontido: resumo, cada suíte e caso (falhas abertas), pedido e resposta
pub fn html(e: &Execucao) -> String {
    let t = e.totais();
    let mut corpo = String::new();
    for suite in &e.suites {
        let _ = write!(
            corpo,
            "<section><h2>{}</h2><p class=\"meta\">{} · {} ms</p>",
            esc(&suite.nome),
            esc(&suite.arquivo),
            suite.duracao_ms
        );
        if let Some(erro) = &suite.erro {
            let _ = write!(
                corpo,
                "<p class=\"falha\">A suíte não rodou: {}</p>",
                esc(erro)
            );
        }
        for c in &suite.casos {
            corpo.push_str(&caso_html(c));
        }
        corpo.push_str("</section>");
    }
    format!(
        r#"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8"><title>AuraFetch · testes de API</title>
<style>
body {{ font: 14px/1.45 system-ui, sans-serif; margin: 2rem auto; max-width: 70rem; padding: 0 1rem; color: #1d1f24; background: #fafafa; }}
h1 {{ font-size: 1.4rem; margin: 0 0 .25rem; }}
h2 {{ font-size: 1.1rem; margin: 2rem 0 .25rem; }}
.meta {{ color: #6b7080; margin: 0 0 .75rem; font-size: .85rem; }}
.resumo {{ display: flex; gap: 1rem; margin: 1rem 0 0; }}
.cartao {{ background: #fff; border: 1px solid #e3e5ea; border-radius: 8px; padding: .6rem 1rem; }}
.cartao b {{ display: block; font-size: 1.4rem; }}
details {{ background: #fff; border: 1px solid #e3e5ea; border-left: 4px solid #2f9e5a; border-radius: 6px; margin: .4rem 0; }}
details.falhou {{ border-left-color: #d64545; }}
details.pulado {{ border-left-color: #c9a227; }}
summary {{ cursor: pointer; padding: .5rem .75rem; }}
summary .tempo {{ color: #6b7080; float: right; }}
.interno {{ padding: 0 .75rem .75rem; }}
table {{ border-collapse: collapse; width: 100%; font-size: .9rem; }}
td, th {{ border-bottom: 1px solid #eef0f3; padding: .3rem .4rem; text-align: left; vertical-align: top; }}
.ok {{ color: #2f9e5a; }} .falha {{ color: #d64545; }}
pre {{ background: #f3f4f7; padding: .6rem; border-radius: 4px; overflow: auto; max-height: 24rem; font-size: .8rem; }}
.diff .menos {{ color: #b42318; }} .diff .mais {{ color: #1a7f4b; }}
</style></head><body>
<h1>Testes de API</h1>
<p class="meta">{inicio}{ambiente} · {dur:.1} s{cancelada}</p>
<div class="resumo">
<div class="cartao"><b class="{cor}">{passaram}/{casos}</b>casos passaram</div>
<div class="cartao"><b>{falharam}</b>falharam</div>
<div class="cartao"><b>{pulados}</b>pulados</div>
<div class="cartao"><b>{vok}/{vt}</b>asserções ok</div>
</div>
{corpo}
<p class="meta">Gerado pelo AuraFetch.</p>
</body></html>
"#,
        inicio = esc(&e.inicio),
        ambiente = if e.ambiente.is_empty() {
            String::new()
        } else {
            format!(" · ambiente {}", esc(&e.ambiente))
        },
        dur = e.duracao_ms as f64 / 1000.0,
        cancelada = if e.cancelada { " · cancelada" } else { "" },
        cor = if e.passou() { "ok" } else { "falha" },
        passaram = t.passaram,
        casos = t.casos,
        falharam = t.falharam,
        pulados = t.pulados,
        vok = t.verificacoes - t.verificacoes_falhas,
        vt = t.verificacoes,
    )
}

// Um caso no HTML (aberto quando falhou)
fn caso_html(c: &ResultadoCaso) -> String {
    let classe = if c.pulado.is_some() {
        "pulado"
    } else if c.passou {
        "passou"
    } else {
        "falhou"
    };
    let marca = if c.pulado.is_some() {
        "○"
    } else if c.passou {
        "✓"
    } else {
        "✗"
    };
    let fase = match c.fase.as_str() {
        "antes" => "[antes] ",
        "depois" => "[depois] ",
        _ => "",
    };
    let mut s = format!(
        "<details class=\"{classe}\"{}><summary>{marca} {fase}{} <span class=\"tempo\">{} ms</span></summary><div class=\"interno\">",
        if classe == "falhou" { " open" } else { "" },
        esc(&c.nome),
        c.duracao_ms
    );
    if let Some(m) = &c.pulado {
        let _ = write!(s, "<p>Pulado: {}</p>", esc(m));
    }
    if let Some(erro) = &c.erro {
        let _ = write!(s, "<p class=\"falha\">{}</p>", esc(erro));
    }
    if !c.verificacoes.is_empty() {
        s.push_str("<table><tr><th></th><th>Asserção</th><th>Esperado</th><th>Obtido</th></tr>");
        for v in &c.verificacoes {
            let _ = write!(
                s,
                "<tr><td class=\"{}\">{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
                if v.passou { "ok" } else { "falha" },
                if v.passou { "✓" } else { "✗" },
                esc(&v.descricao),
                esc(&v.esperado),
                esc(&v.obtido)
            );
            if !v.diff.is_empty() {
                s.push_str("<tr><td></td><td colspan=\"3\"><pre class=\"diff\">");
                for l in &v.diff {
                    let cls = if l.starts_with('-') {
                        "menos"
                    } else if l.starts_with('+') {
                        "mais"
                    } else {
                        ""
                    };
                    let _ = writeln!(s, "<span class=\"{cls}\">{}</span>", esc(l));
                }
                s.push_str("</pre></td></tr>");
            }
        }
        s.push_str("</table>");
    }
    if !c.extraidas.is_empty() {
        let lista: Vec<String> = c
            .extraidas
            .iter()
            .map(|(k, v)| format!("{} = {}", esc(k), esc(v)))
            .collect();
        let _ = write!(s, "<p class=\"meta\">Extraído: {}</p>", lista.join(" · "));
    }
    if !c.pedido.url.is_empty() {
        let headers: String = c
            .pedido
            .headers
            .iter()
            .map(|(k, v)| format!("{k}: {v}\n"))
            .collect();
        let _ = write!(
            s,
            "<p><b>Pedido</b></p><pre>{} {}\n{}\n{}</pre>",
            esc(&c.pedido.metodo),
            esc(&c.pedido.url),
            esc(&headers),
            esc(&c.pedido.corpo)
        );
    }
    if let Some(r) = &c.resposta {
        let headers: String = r
            .headers
            .iter()
            .map(|(k, v)| format!("{k}: {v}\n"))
            .collect();
        let _ = write!(
            s,
            "<p><b>Resposta</b> {} · {} ms{}</p><pre>{}\n{}</pre>",
            r.status,
            r.tempo_ms,
            if r.cortado { " · corpo cortado" } else { "" },
            esc(&headers),
            esc(&r.corpo)
        );
    }
    s.push_str("</div></details>");
    s
}
// #endregion

// #region JUnit XML
// O JUnit que GitHub Actions, GitLab e Jenkins leem: uma testsuite por suíte
pub fn junit(e: &Execucao) -> String {
    // As contagens do JUnit são das <testcase> (com [antes]/[depois] e a suíte que não carregou)
    let todos = || e.suites.iter().flat_map(|s| s.casos.iter());
    let suites_com_erro = e.suites.iter().filter(|s| s.erro.is_some()).count();
    let erros = todos()
        .filter(|c| c.pulado.is_none() && c.erro_sem_resposta())
        .count()
        + suites_com_erro;
    let falhas = todos()
        .filter(|c| !c.passou && c.pulado.is_none() && !c.erro_sem_resposta())
        .count();
    let mut s = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<testsuites name=\"AuraFetch\" tests=\"{}\" failures=\"{falhas}\" errors=\"{erros}\" skipped=\"{}\" time=\"{:.3}\" timestamp=\"{}\">\n",
        todos().count() + suites_com_erro,
        todos().filter(|c| c.pulado.is_some()).count(),
        e.duracao_ms as f64 / 1000.0,
        xml(&e.inicio)
    );
    for suite in &e.suites {
        let falhas = suite
            .casos
            .iter()
            .filter(|c| !c.passou && c.pulado.is_none() && !c.erro_sem_resposta())
            .count();
        let erros = suite
            .casos
            .iter()
            .filter(|c| c.pulado.is_none() && c.erro_sem_resposta())
            .count()
            + usize::from(suite.erro.is_some());
        let pulados = suite.casos.iter().filter(|c| c.pulado.is_some()).count();
        let _ = writeln!(
            s,
            "  <testsuite name=\"{}\" tests=\"{}\" failures=\"{falhas}\" errors=\"{erros}\" skipped=\"{pulados}\" time=\"{:.3}\" file=\"{}\">",
            xml(&suite.nome),
            suite.casos.len() + usize::from(suite.erro.is_some()),
            suite.duracao_ms as f64 / 1000.0,
            xml(&suite.arquivo)
        );
        if let Some(erro) = &suite.erro {
            let _ = writeln!(
                s,
                "    <testcase name=\"(suíte)\" classname=\"{}\"><error message=\"{}\"/></testcase>",
                xml(&suite.nome),
                xml(erro)
            );
        }
        for c in &suite.casos {
            let nome = match c.fase.as_str() {
                "antes" => format!("[antes] {}", c.nome),
                "depois" => format!("[depois] {}", c.nome),
                _ => c.nome.clone(),
            };
            let _ = write!(
                s,
                "    <testcase name=\"{}\" classname=\"{}\" time=\"{:.3}\"",
                xml(&nome),
                xml(&suite.nome),
                c.duracao_ms as f64 / 1000.0
            );
            if let Some(m) = &c.pulado {
                let _ = writeln!(s, "><skipped message=\"{}\"/></testcase>", xml(m));
            } else if c.passou {
                s.push_str("/>\n");
            } else {
                let falhas: Vec<String> = c
                    .erro
                    .iter()
                    .cloned()
                    .chain(c.verificacoes.iter().filter(|v| !v.passou).map(|v| {
                        format!(
                            "{}: esperado {}, obtido {}",
                            v.descricao, v.esperado, v.obtido
                        )
                    }))
                    .collect();
                let detalhe: String = c
                    .verificacoes
                    .iter()
                    .filter(|v| !v.passou)
                    .flat_map(|v| v.diff.iter().map(|l| format!("{l}\n")))
                    .collect();
                let marca = if c.erro_sem_resposta() {
                    "error"
                } else {
                    "failure"
                };
                let _ = writeln!(
                    s,
                    "><{marca} message=\"{}\">{}</{marca}></testcase>",
                    xml(&falhas.join("; ")),
                    xml(&format!("{}\n{detalhe}", falhas.join("\n")))
                );
            }
        }
        s.push_str("  </testsuite>\n");
    }
    s.push_str("</testsuites>\n");
    s
}
// #endregion

// #region Auxiliares
// Escapa texto para HTML
fn esc(t: &str) -> String {
    t.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

// Escapa texto para XML (sem os caracteres de controle que o XML 1.0 não aceita)
fn xml(t: &str) -> String {
    esc(t)
        .replace('\'', "&apos;")
        .chars()
        .filter(|c| !c.is_control() || matches!(c, '\n' | '\t' | '\r'))
        .collect()
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::super::assercoes::Verificacao;
    use super::super::execucao::{Execucao, ResultadoCaso, ResultadoSuite};
    use super::*;

    // Uma execução com um caso verde, um vermelho (com diff) e um pulado
    fn exemplo() -> Execucao {
        let ok = ResultadoCaso {
            nome: "Lista".into(),
            fase: "caso".into(),
            passou: true,
            ..Default::default()
        };
        let ruim = ResultadoCaso {
            nome: "Cria <animal>".into(),
            fase: "caso".into(),
            verificacoes: vec![Verificacao {
                descricao: "status".into(),
                passou: false,
                esperado: "201".into(),
                obtido: "409".into(),
                diff: vec!["- \"a\"".into(), "+ \"b\"".into()],
            }],
            ..Default::default()
        };
        let pulado = ResultadoCaso {
            nome: "Apaga".into(),
            fase: "caso".into(),
            pulado: Some("execução interrompida".into()),
            ..Default::default()
        };
        Execucao {
            inicio: "2026-12-25T03:00:00-03:00".into(),
            ambiente: "dev".into(),
            suites: vec![ResultadoSuite {
                nome: "Animais".into(),
                casos: vec![ok, ruim, pulado],
                ..Default::default()
            }],
            duracao_ms: 1200,
            cancelada: false,
        }
    }

    // O JUnit tem as contagens, a falha com a mensagem e o skipped; o texto é escapado
    #[test]
    fn junit_e_html() {
        let e = exemplo();
        let j = junit(&e);
        assert!(j.contains("tests=\"3\" failures=\"1\" errors=\"0\" skipped=\"1\""));
        assert!(j.contains("name=\"Cria &lt;animal&gt;\""));
        assert!(j.contains("failure message=\"status: esperado 201, obtido 409\""));
        assert!(j.contains("<skipped message=\"execução interrompida\"/>"));
        let h = html(&e);
        assert!(h.contains("<b class=\"falha\">1/3</b>"));
        assert!(h.contains("<details class=\"falhou\" open>"));
        assert!(h.contains("<span class=\"menos\">- &quot;a&quot;</span>"));
        let t = texto(&e, false);
        assert!(t.contains("✗ Cria <animal>"));
        assert!(t.contains("status: esperado 201, obtido 409"));
        assert!(t.contains("1 de 3 casos passaram, 1 falharam, 1 pulados"));
    }
}
// #endregion
