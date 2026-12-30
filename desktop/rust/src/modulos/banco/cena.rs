//! O desenho do diagrama de banco: a rota de cada ligação (a mesma da tela) e o SVG exportado,
//! com os cards, os tipos, os marcadores de PK/FK, os nulos e a cardinalidade nas pontas.

use std::fmt::Write;

use crate::compartilhado::desenho::escapar;
use crate::modulos::banco::layout::{self, Caixa, LINHA, TITULO};
use crate::modulos::banco::modelo::{Cardinalidade, Diagrama, Ligacao};

// #region Cores
/// As cores do desenho (as mesmas da tela no tema claro).
pub mod cor {
    pub const FUNDO: &str = "#F8FAFC";
    pub const CARD: &str = "#FFFFFF";
    pub const BORDA: &str = "#CBD5E1";
    pub const TITULO: &str = "#1E293B";
    pub const TITULO_VIEW: &str = "#475569";
    pub const TEXTO: &str = "#0F172A";
    pub const TIPO: &str = "#64748B";
    pub const PK: &str = "#D97706";
    pub const FK: &str = "#2563EB";
    pub const REAL: &str = "#475569";
    pub const INFERIDA: &str = "#A855F7";
    pub const DESTAQUE: &str = "#0EA5E9";
    pub const NULO: &str = "#94A3B8";
    /// A linha de herança e de partição (filha → mãe).
    pub const HERANCA: &str = "#0D9488";
}
// #endregion

// #region Rotas
/// O caminho de uma ligação: as pontas, o lado de saída de cada uma (−1 esquerda, 1 direita).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rota {
    pub inicio: (f32, f32),
    pub fim: (f32, f32),
    pub lado_inicio: f32,
    pub lado_fim: f32,
}

impl Rota {
    // Os pontos de controle da curva (saem na horizontal de cada lado)
    pub fn controles(&self) -> ((f32, f32), (f32, f32)) {
        let distancia = ((self.fim.0 - self.inicio.0).abs() / 2.0).clamp(40.0, 160.0);
        (
            (self.inicio.0 + self.lado_inicio * distancia, self.inicio.1),
            (self.fim.0 + self.lado_fim * distancia, self.fim.1),
        )
    }
}

/// Quanto a ponta sai do card antes da curva (onde fica o marcador de cardinalidade).
pub const PONTA: f32 = 18.0;

// A rota entre os campos das duas tabelas (laço à direita quando a tabela aponta para si)
pub fn rota(diagrama: &Diagrama, ligacao: &Ligacao, ligacoes: &[Ligacao]) -> Option<Rota> {
    let de = diagrama.tabela(&ligacao.de).filter(|t| !t.oculta)?;
    let para = diagrama.tabela(&ligacao.para).filter(|t| !t.oculta)?;
    let mostrar_schema = diagrama.opcoes.mostrar_schema;
    let a = layout::caixa(de, ligacoes, &layout::titulo(de, mostrar_schema));
    let b = layout::caixa(para, ligacoes, &layout::titulo(para, mostrar_schema));
    let y_de = ligacao
        .de_colunas
        .first()
        .and_then(|c| layout::y_do_campo(de, ligacoes, c))
        .unwrap_or(a.y + TITULO / 2.0);
    let y_para = ligacao
        .para_colunas
        .first()
        .and_then(|c| layout::y_do_campo(para, ligacoes, c))
        .unwrap_or(b.y + TITULO / 2.0);
    if ligacao.de == ligacao.para {
        let x = a.x + a.largura;
        return Some(Rota {
            inicio: (x + PONTA, y_de),
            fim: (x + PONTA, y_para.min(y_de - 1.0).max(a.y + TITULO / 2.0)),
            lado_inicio: 1.0,
            lado_fim: 1.0,
        });
    }
    let (lado_a, lado_b) = lados(&a, &b);
    let ponto = |c: &Caixa, lado: f32, y: f32| {
        (
            if lado > 0.0 {
                c.x + c.largura + PONTA
            } else {
                c.x - PONTA
            },
            y,
        )
    };
    Some(Rota {
        inicio: ponto(&a, lado_a, y_de),
        fim: ponto(&b, lado_b, y_para),
        lado_inicio: lado_a,
        lado_fim: lado_b,
    })
}

// De que lado cada card sai: frente a frente, ou do mesmo lado quando estão empilhados
fn lados(a: &Caixa, b: &Caixa) -> (f32, f32) {
    if a.x + a.largura < b.x {
        (1.0, -1.0)
    } else if b.x + b.largura < a.x {
        (-1.0, 1.0)
    } else if a.centro().0 <= b.centro().0 {
        (-1.0, -1.0)
    } else {
        (1.0, 1.0)
    }
}

// Os traços do marcador de cardinalidade numa ponta: `muitos` é o pé de galinha; o `um` é
// a barra; `opcional` põe o círculo (zero)
pub fn marcador(
    ponto: (f32, f32),
    lado: f32,
    muitos: bool,
    opcional: bool,
) -> (Vec<((f32, f32), (f32, f32))>, Option<(f32, f32)>) {
    let (x, y) = ponto;
    let card = x - lado * PONTA;
    let mut tracos = vec![((card, y), (x, y))];
    if muitos {
        tracos.push(((card, y - 6.0), (card + lado * 9.0, y)));
        tracos.push(((card, y + 6.0), (card + lado * 9.0, y)));
    } else {
        tracos.push(((card + lado * 6.0, y - 6.0), (card + lado * 6.0, y + 6.0)));
    }
    let circulo = opcional.then_some((card + lado * 13.0, y));
    if !opcional {
        tracos.push(((card + lado * 12.0, y - 6.0), (card + lado * 12.0, y + 6.0)));
    }
    (tracos, circulo)
}
// #endregion

// #region SVG
// O diagrama inteiro em SVG (só as tabelas visíveis; `destaque` realça uma tabela e as ligadas)
// Os retângulos dos cards visíveis em px do SVG exportado (para o pôster em PDF pular as
// folhas vazias)
pub fn caixas_no_svg(diagrama: &Diagrama) -> Vec<(f32, f32, f32, f32)> {
    let ligacoes = diagrama.todas_ligacoes();
    let limites = layout::limites(diagrama);
    let margem = 40.0;
    let (ox, oy) = (limites.x - margem, limites.y - margem);
    diagrama
        .tabelas
        .iter()
        .filter(|t| !t.oculta)
        .map(|t| {
            layout::caixa(
                t,
                &ligacoes,
                &layout::titulo(t, diagrama.opcoes.mostrar_schema),
            )
        })
        .map(|c| (c.x - ox, c.y - oy, c.largura, c.altura))
        .collect()
}

pub fn svg(diagrama: &Diagrama, destaque: Option<&str>) -> String {
    let ligacoes = diagrama.todas_ligacoes();
    let limites = layout::limites(diagrama);
    let margem = 40.0;
    let (ox, oy) = (limites.x - margem, limites.y - margem);
    let legenda = format!(
        "{} · {} tabela(s) · PK chave primária · FK chave estrangeira · ? aceita nulo · linha tracejada = FK inferida pelo nome{}",
        if diagrama.nome.is_empty() {
            "Diagrama"
        } else {
            &diagrama.nome
        },
        diagrama.tabelas.iter().filter(|t| !t.oculta).count(),
        if diagrama
            .tabelas
            .iter()
            .any(|t| !t.oculta && (!t.particao_de.is_empty() || !t.herda.is_empty()))
        {
            " · seta = herança"
        } else {
            ""
        }
    );
    // A imagem tem pelo menos a largura da legenda (num diagrama estreito ela era cortada)
    let (largura, altura) = (
        (limites.largura + margem * 2.0).max(legenda.chars().count() as f32 * 6.3 + margem * 2.0),
        limites.altura + margem * 2.0 + 24.0,
    );
    let relacionadas = relacionadas(&ligacoes, destaque);

    let mut s = String::new();
    let _ = write!(
        s,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{largura:.0}" height="{altura:.0}" viewBox="{ox:.1} {oy:.1} {largura:.1} {altura:.1}" font-family="DejaVu Sans, Inter, Arial, sans-serif">"#
    );
    let _ = write!(
        s,
        r#"<rect x="{ox:.1}" y="{oy:.1}" width="{largura:.1}" height="{altura:.1}" fill="{}"/>"#,
        cor::FUNDO
    );

    // Ligações por baixo dos cards
    for l in &ligacoes {
        let Some(r) = rota(diagrama, l, &ligacoes) else {
            continue;
        };
        let realce = destaque.is_some_and(|d| l.de == d || l.para == d);
        let apagada = destaque.is_some() && !realce;
        let cor_linha = if realce {
            cor::DESTAQUE
        } else if l.inferida {
            cor::INFERIDA
        } else {
            cor::REAL
        };
        let opacidade = if apagada { 0.25 } else { 1.0 };
        let traco = if l.inferida {
            r#" stroke-dasharray="6 4""#
        } else {
            ""
        };
        let ((c1x, c1y), (c2x, c2y)) = r.controles();
        let _ = write!(
            s,
            r#"<path d="M{:.1} {:.1} C{c1x:.1} {c1y:.1} {c2x:.1} {c2y:.1} {:.1} {:.1}" fill="none" stroke="{cor_linha}" stroke-width="{}" opacity="{opacidade}"{traco}/>"#,
            r.inicio.0,
            r.inicio.1,
            r.fim.0,
            r.fim.1,
            if realce { 2.2 } else { 1.4 }
        );
        let Cardinalidade {
            um_para_um,
            opcional,
        } = diagrama.cardinalidade(l);
        for (ponto, lado, muitos, zero) in [
            (r.inicio, r.lado_inicio, !um_para_um, false),
            (r.fim, r.lado_fim, false, opcional),
        ] {
            let (tracos, circulo) = marcador(ponto, lado, muitos, zero);
            for ((x1, y1), (x2, y2)) in tracos {
                let _ = write!(
                    s,
                    r#"<line x1="{x1:.1}" y1="{y1:.1}" x2="{x2:.1}" y2="{y2:.1}" stroke="{cor_linha}" stroke-width="1.4" opacity="{opacidade}"/>"#
                );
            }
            if let Some((cx, cy)) = circulo {
                let _ = write!(
                    s,
                    r#"<circle cx="{cx:.1}" cy="{cy:.1}" r="4" fill="{}" stroke="{cor_linha}" stroke-width="1.4" opacity="{opacidade}"/>"#,
                    cor::FUNDO
                );
            }
        }
    }

    // Herança e partição: linha tracejada da filha para a mãe, com a seta vazada na mãe
    let caixa_de = |id: &str| {
        diagrama
            .tabelas
            .iter()
            .find(|t| !t.oculta && t.id() == id)
            .map(|t| {
                layout::caixa(
                    t,
                    &ligacoes,
                    &layout::titulo(t, diagrama.opcoes.mostrar_schema),
                )
            })
    };
    for t in diagrama.tabelas.iter().filter(|t| !t.oculta) {
        let maes = std::iter::once(&t.particao_de)
            .filter(|m| !m.is_empty())
            .chain(t.herda.iter());
        let filha = layout::caixa(
            t,
            &ligacoes,
            &layout::titulo(t, diagrama.opcoes.mostrar_schema),
        );
        for mae in maes {
            let Some(m) = caixa_de(mae) else { continue };
            let (x1, y1) = (filha.x + filha.largura / 2.0, filha.y);
            let (mx, my) = (m.x + m.largura / 2.0, m.y + m.altura);
            // A ponta na borda da mãe mais perto da filha (embaixo, em cima ou dos lados)
            let (x2, y2, dx, dy) = if y1 >= my {
                (mx, my, 0.0, 1.0)
            } else if filha.y + filha.altura <= m.y {
                (mx, m.y, 0.0, -1.0)
            } else if filha.x >= m.x + m.largura {
                (m.x + m.largura, m.y + m.altura / 2.0, 1.0, 0.0)
            } else {
                (m.x, m.y + m.altura / 2.0, -1.0, 0.0)
            };
            let (x1, y1) = if dy < 0.0 {
                (x1, filha.y + filha.altura)
            } else if dx > 0.0 {
                (filha.x, filha.y + filha.altura / 2.0)
            } else if dx < 0.0 {
                (filha.x + filha.largura, filha.y + filha.altura / 2.0)
            } else {
                (x1, y1)
            };
            let _ = write!(
                s,
                r#"<line x1="{x1:.1}" y1="{y1:.1}" x2="{:.1}" y2="{:.1}" stroke="{}" stroke-width="1.4" stroke-dasharray="5 3"/>"#,
                x2 + dx * 9.0,
                y2 + dy * 9.0,
                cor::HERANCA
            );
            // A seta: um triângulo vazado com a ponta na mãe
            let (px, py) = (-dy, dx);
            let _ = write!(
                s,
                r#"<path d="M{x2:.1} {y2:.1} L{:.1} {:.1} L{:.1} {:.1} Z" fill="{}" stroke="{}" stroke-width="1.4"/>"#,
                x2 + dx * 9.0 + px * 5.0,
                y2 + dy * 9.0 + py * 5.0,
                x2 + dx * 9.0 - px * 5.0,
                y2 + dy * 9.0 - py * 5.0,
                cor::FUNDO,
                cor::HERANCA
            );
        }
    }

    // Cards
    for t in diagrama.tabelas.iter().filter(|t| !t.oculta) {
        let id = t.id();
        let titulo = layout::titulo(t, diagrama.opcoes.mostrar_schema);
        let c = layout::caixa(t, &ligacoes, &titulo);
        let em_destaque = destaque == Some(id.as_str());
        let apagado = destaque.is_some() && !em_destaque && !relacionadas.contains(&id);
        let opacidade = if apagado { 0.35 } else { 1.0 };
        let borda = if em_destaque {
            cor::DESTAQUE
        } else if relacionadas.contains(&id) {
            cor::FK
        } else {
            cor::BORDA
        };
        let _ = write!(s, r#"<g opacity="{opacidade}">"#);
        let _ = write!(
            s,
            r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="8" fill="{}" stroke="{borda}" stroke-width="{}"/>"#,
            c.x,
            c.y,
            c.largura,
            c.altura,
            cor::CARD,
            if em_destaque { 2.5 } else { 1.0 }
        );
        let fundo_titulo = if t.view {
            cor::TITULO_VIEW
        } else {
            cor::TITULO
        };
        let _ = write!(
            s,
            r#"<path d="M{x:.1} {y2:.1} V{y:.1} Q{x:.1} {y0:.1} {x8:.1} {y0:.1} H{xr8:.1} Q{xr:.1} {y0:.1} {xr:.1} {y:.1} V{y2:.1} Z" fill="{fundo_titulo}"/>"#,
            x = c.x,
            y0 = c.y,
            y = c.y + 8.0,
            y2 = c.y + TITULO,
            x8 = c.x + 8.0,
            xr = c.x + c.largura,
            xr8 = c.x + c.largura - 8.0
        );
        let rotulo = if t.view {
            format!("{} (view)", escapar(&titulo))
        } else {
            escapar(&titulo)
        };
        let _ = write!(
            s,
            r##"<text x="{:.1}" y="{:.1}" font-size="13" font-weight="bold" fill="#FFFFFF">{rotulo}</text>"##,
            c.x + 12.0,
            c.y + 21.0
        );
        let colunas = layout::colunas_visiveis(t, &ligacoes);
        for (i, col) in colunas.iter().enumerate() {
            let y = c.y + TITULO + i as f32 * LINHA;
            let fk = ligacoes
                .iter()
                .any(|l| l.de == id && l.de_colunas.contains(&col.nome));
            if i % 2 == 1 {
                let _ = write!(
                    s,
                    r##"<rect x="{:.1}" y="{y:.1}" width="{:.1}" height="{LINHA}" fill="#F1F5F9"/>"##,
                    c.x + 1.0,
                    c.largura - 2.0
                );
            }
            let (sigla, cor_sigla) = if col.pk {
                ("PK", cor::PK)
            } else if fk {
                ("FK", cor::FK)
            } else if col.unico {
                ("UQ", cor::TIPO)
            } else {
                ("", cor::TIPO)
            };
            if !sigla.is_empty() {
                let _ = write!(
                    s,
                    r#"<text x="{:.1}" y="{:.1}" font-size="9" font-weight="bold" fill="{cor_sigla}">{sigla}</text>"#,
                    c.x + 10.0,
                    y + 15.0
                );
            }
            let peso = if col.pk { r#" font-weight="bold""# } else { "" };
            let _ = write!(
                s,
                r#"<text x="{:.1}" y="{:.1}" font-size="12" fill="{}"{peso}>{}</text>"#,
                c.x + 32.0,
                y + 15.0,
                cor::TEXTO,
                escapar(&col.nome)
            );
            let tipo = abreviar(&col.tipo, 26);
            let nulo = if col.nulo { "?" } else { "" };
            let _ = write!(
                s,
                r#"<text x="{:.1}" y="{:.1}" font-size="11" text-anchor="end" fill="{}">{}<tspan fill="{}">{nulo}</tspan></text>"#,
                c.x + c.largura - 10.0,
                y + 15.0,
                cor::TIPO,
                escapar(&tipo),
                cor::NULO
            );
        }
        // A partição sem campo próprio: de quem é e os limites, em vez da caixa vazia
        if colunas.is_empty() && !t.particao_de.is_empty() {
            let mae = t.particao_de.rsplit('.').next().unwrap_or(&t.particao_de);
            // Os limites curtos: `FROM 2026-01-01 TO 2027-01-01`, `IN 1, 2`, `DEFAULT`
            let limites = t
                .limites
                .trim()
                .trim_start_matches("FOR VALUES ")
                .replace(['(', ')', '\''], " ")
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .replace(" ,", ",");
            let texto = if limites.is_empty() {
                format!("partição de {mae}")
            } else {
                limites
            };
            let cabe = ((c.largura - 20.0) / 5.4).max(8.0) as usize;
            let _ = write!(
                s,
                r#"<text x="{:.1}" y="{:.1}" font-size="10" font-style="italic" fill="{}">{}</text>"#,
                c.x + 12.0,
                c.y + TITULO + 15.0,
                cor::HERANCA,
                escapar(&abreviar(&texto, cabe))
            );
        }
        // A mãe particionada: a lista das partições logo abaixo da caixa
        if !t.particao.is_empty() {
            let partes: Vec<&str> = diagrama
                .tabelas
                .iter()
                .filter(|p| p.particao_de == id)
                .map(|p| p.nome.as_str())
                .collect();
            if !partes.is_empty() {
                // Até duas linhas no vão entre as caixas; o que não cabe vira "e mais N"
                let cabe = ((c.largura + 30.0) / 5.6).max(16.0) as usize;
                let mut linhas = vec![format!("{} partição(ões):", partes.len())];
                let mut mostradas = 0;
                for (k, p) in partes.iter().enumerate() {
                    let atual = linhas.last_mut().unwrap();
                    let item = if k + 1 < partes.len() {
                        format!(" {p},")
                    } else {
                        format!(" {p}")
                    };
                    if atual.chars().count() + item.chars().count() <= cabe {
                        atual.push_str(&item);
                    } else if linhas.len() < 2 {
                        linhas.push(item.trim_start().to_string());
                    } else {
                        break;
                    }
                    mostradas += 1;
                }
                if mostradas < partes.len() {
                    let fim = linhas.last_mut().unwrap();
                    *fim = abreviar(fim, cabe.saturating_sub(12));
                    fim.push_str(&format!(" e mais {}", partes.len() - mostradas));
                }
                for (k, l) in linhas.iter().enumerate() {
                    let _ = write!(
                        s,
                        r#"<text x="{:.1}" y="{:.1}" font-size="10" fill="{}">{}</text>"#,
                        c.x + 4.0,
                        c.y + c.altura + 13.0 + k as f32 * 12.0,
                        cor::HERANCA,
                        escapar(l)
                    );
                }
            }
        }
        let escondidos = t.colunas.len() - colunas.len();
        if escondidos > 0 {
            let y = c.y + TITULO + colunas.len() as f32 * LINHA;
            let _ = write!(
                s,
                r#"<text x="{:.1}" y="{:.1}" font-size="11" font-style="italic" fill="{}">+ {escondidos} campo(s) oculto(s)</text>"#,
                c.x + 32.0,
                y + 15.0,
                cor::TIPO
            );
        }
        s.push_str("</g>");
    }

    // Legenda
    let ly = limites.y + limites.altura + margem - 4.0;
    let _ = write!(
        s,
        r#"<text x="{:.1}" y="{ly:.1}" font-size="11" fill="{}">{}</text>"#,
        limites.x,
        cor::TIPO,
        escapar(&legenda)
    );
    s.push_str("</svg>");
    s
}

// As tabelas ligadas à destacada (nos dois sentidos)
pub fn relacionadas(ligacoes: &[Ligacao], destaque: Option<&str>) -> Vec<String> {
    let Some(d) = destaque else { return Vec::new() };
    let mut lista: Vec<String> = ligacoes
        .iter()
        .filter_map(|l| {
            if l.de == d {
                Some(l.para.clone())
            } else if l.para == d {
                Some(l.de.clone())
            } else {
                None
            }
        })
        .collect();
    lista.sort();
    lista.dedup();
    lista
}

// Corta um texto longo com reticências
pub fn abreviar(texto: &str, maximo: usize) -> String {
    if texto.chars().count() <= maximo {
        return texto.to_string();
    }
    format!("{}…", texto.chars().take(maximo - 1).collect::<String>())
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;
    use crate::modulos::banco::importar::importar;

    // A partição mostra de quem é e os limites; a mãe, a lista; e a seta de herança entre elas
    #[test]
    fn particoes_no_desenho() {
        let mut d = importar(
            "CREATE TABLE medicao (id int, dt date NOT NULL, v numeric) PARTITION BY RANGE (dt);\n\
             CREATE TABLE medicao_2026 PARTITION OF medicao FOR VALUES FROM ('2026-01-01') TO ('2027-01-01');\n\
             CREATE TABLE medicao_def PARTITION OF medicao DEFAULT;\n\
             CREATE TABLE base (a int); CREATE TABLE filha (b int) INHERITS (base);",
            "x",
        )
        .unwrap()
        .diagrama;
        crate::modulos::banco::layout::organizar(&mut d);
        let svg = svg(&d, None);
        assert!(svg.contains("FROM 2026-01-01 TO 2027-01-01"), "{svg}");
        assert!(svg.contains("2 partição(ões): medicao_2026,"), "{svg}");
        assert!(svg.contains("medicao_def"), "{svg}");
        assert_eq!(svg.matches(cor::HERANCA).count() >= 6, true);
        if let Ok(arquivo) = std::env::var("AURAFETCH_PNG_PARTICOES") {
            let png = crate::compartilhado::desenho::svg_para_png(&svg, 2.0).unwrap();
            std::fs::write(arquivo, png).unwrap();
        }
    }

    // Um diagrama pequeno, organizado
    fn exemplo() -> Diagrama {
        let sql = "CREATE TABLE lote (id int primary key, nome text);\
                   CREATE TABLE animal (id int primary key, lote_id int REFERENCES lote(id), mae_id int, brinco text unique);\
                   CREATE TABLE vacina (id int primary key, animal_id int not null);";
        let mut d = importar(sql, "manejo <teste>").unwrap().diagrama;
        layout::organizar(&mut d);
        d
    }

    #[test]
    fn svg_tem_cards_ligacoes_e_inferidas() {
        let s = svg(&exemplo(), None);
        assert!(s.starts_with("<svg") && s.ends_with("</svg>"));
        assert!(s.contains(">animal<") && s.contains(">lote<") && s.contains(">vacina<"));
        assert!(s.contains("manejo &lt;teste&gt;"));
        assert_eq!(
            s.matches("stroke-dasharray").count(),
            1,
            "vacina.animal_id é inferida"
        );
        assert!(crate::compartilhado::desenho::svg_para_png(&s, 1.0).is_ok());
    }

    #[test]
    fn destaque_relaciona() {
        let d = exemplo();
        let l = d.todas_ligacoes();
        assert_eq!(
            relacionadas(&l, Some("animal")),
            vec!["lote".to_string(), "vacina".to_string()]
        );
    }

    #[test]
    fn rotas_frente_a_frente() {
        let d = exemplo();
        let l = d.todas_ligacoes();
        let fk = l
            .iter()
            .find(|x| x.de == "animal" && x.para == "lote")
            .unwrap();
        let r = rota(&d, fk, &l).unwrap();
        assert_eq!(
            (r.lado_inicio, r.lado_fim),
            (-1.0, 1.0),
            "lote fica à esquerda"
        );
    }
}
// #endregion
