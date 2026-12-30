//! A geometria dos cards (a mesma na tela e nas exportações) e o layout automático: as tabelas
//! em camadas pela dependência das FKs (as referenciadas à esquerda), as soltas numa grade
//! no fim. Camadas altas demais quebram em subcolunas.

use std::collections::BTreeMap;

use crate::modulos::banco::modelo::{Diagrama, Ligacao, Tabela};

// #region Medidas
/// Altura do título do card.
pub const TITULO: f32 = 32.0;
/// Altura de cada linha de campo.
pub const LINHA: f32 = 22.0;
/// Margem de baixo do card.
pub const RODAPE: f32 = 6.0;
/// Largura mínima e máxima do card.
pub const LARGURA_MIN: f32 = 180.0;
pub const LARGURA_MAX: f32 = 360.0;
/// Largura média de um caractere na fonte de 12px (para medir sem a tela).
pub const CARACTERE: f32 = 6.9;
/// Espaço entre camadas e entre cards.
const ESPACO_X: f32 = 110.0;
const ESPACO_Y: f32 = 40.0;
/// Altura máxima de uma coluna antes de quebrar.
const ALTURA_COLUNA: f32 = 2200.0;
// #endregion

// #region Geometria do card
/// O retângulo de um card no diagrama.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Caixa {
    pub x: f32,
    pub y: f32,
    pub largura: f32,
    pub altura: f32,
}

impl Caixa {
    // O ponto está dentro
    pub fn contem(&self, x: f32, y: f32) -> bool {
        x >= self.x && x <= self.x + self.largura && y >= self.y && y <= self.y + self.altura
    }

    // O centro
    pub fn centro(&self) -> (f32, f32) {
        (self.x + self.largura / 2.0, self.y + self.altura / 2.0)
    }
}

// Os campos visíveis do card: todos, ou só PK e FKs quando compacto
pub fn colunas_visiveis<'a>(
    tabela: &'a Tabela,
    ligacoes: &[Ligacao],
) -> Vec<&'a crate::modulos::banco::modelo::Coluna> {
    if !tabela.compacta {
        return tabela.colunas.iter().collect();
    }
    let id = tabela.id();
    tabela
        .colunas
        .iter()
        .filter(|c| {
            c.pk || ligacoes
                .iter()
                .any(|l| l.de == id && l.de_colunas.contains(&c.nome))
        })
        .collect()
}

// A largura do card pelo maior texto (nome da tabela ou campo + tipo)
pub fn largura(tabela: &Tabela, titulo: &str) -> f32 {
    let maior_campo = tabela
        .colunas
        .iter()
        .map(|c| c.nome.chars().count() + c.tipo.chars().count().min(26) + 6)
        .max()
        .unwrap_or(0);
    let caracteres = maior_campo.max(titulo.chars().count() + 4) as f32;
    (caracteres * CARACTERE + 24.0).clamp(LARGURA_MIN, LARGURA_MAX)
}

// A caixa do card na posição salva
pub fn caixa(tabela: &Tabela, ligacoes: &[Ligacao], titulo: &str) -> Caixa {
    let linhas = colunas_visiveis(tabela, ligacoes).len().max(1) as f32;
    let escondidos =
        if tabela.compacta && colunas_visiveis(tabela, ligacoes).len() < tabela.colunas.len() {
            LINHA
        } else {
            0.0
        };
    Caixa {
        x: tabela.x,
        y: tabela.y,
        largura: largura(tabela, titulo),
        altura: TITULO + linhas * LINHA + RODAPE + escondidos,
    }
}

// O título do card (com o schema quando a opção pede)
pub fn titulo(tabela: &Tabela, mostrar_schema: bool) -> String {
    if mostrar_schema && !tabela.schema.is_empty() {
        tabela.id()
    } else {
        tabela.nome.clone()
    }
}

// A altura do meio da linha do campo no card (para a ponta da ligação)
pub fn y_do_campo(tabela: &Tabela, ligacoes: &[Ligacao], campo: &str) -> Option<f32> {
    colunas_visiveis(tabela, ligacoes)
        .iter()
        .position(|c| c.nome.eq_ignore_ascii_case(campo))
        .map(|i| tabela.y + TITULO + i as f32 * LINHA + LINHA / 2.0)
}
// #endregion

// #region Layout automático
// Reposiciona as tabelas visíveis: camadas pelas FKs, soltas numa grade no fim
pub fn organizar(diagrama: &mut Diagrama) {
    let ligacoes = diagrama.todas_ligacoes();
    let mostrar_schema = diagrama.opcoes.mostrar_schema;
    let visiveis: Vec<String> = diagrama
        .tabelas
        .iter()
        .filter(|t| !t.oculta)
        .map(|t| t.id())
        .collect();
    let ligadas: Vec<&Ligacao> = ligacoes
        .iter()
        .filter(|l| l.de != l.para && visiveis.contains(&l.de) && visiveis.contains(&l.para))
        .collect();

    // Camada: 0 para quem não referencia ninguém; senão 1 + a maior das referenciadas
    let mut camada: BTreeMap<String, usize> = visiveis.iter().map(|id| (id.clone(), 0)).collect();
    for _ in 0..visiveis.len().min(64) {
        let mut mudou = false;
        for l in &ligadas {
            let alvo = camada[&l.para] + 1;
            if camada[&l.de] < alvo && alvo < visiveis.len() {
                camada.insert(l.de.clone(), alvo);
                mudou = true;
            }
        }
        if !mudou {
            break;
        }
    }
    let soltas: Vec<String> = visiveis
        .iter()
        .filter(|id| !ligadas.iter().any(|l| l.de == **id || l.para == **id))
        .cloned()
        .collect();

    // Monta as colunas (cada camada em ordem de nome; quebra as altas demais)
    let mut camadas: BTreeMap<usize, Vec<String>> = BTreeMap::new();
    for id in visiveis.iter().filter(|id| !soltas.contains(id)) {
        camadas.entry(camada[id]).or_default().push(id.clone());
    }
    // Cada camada vira uma ou mais pilhas (quebra as altas demais)
    let mut pilhas: Vec<(Vec<String>, f32, f32)> = Vec::new();
    for (_, ids) in camadas {
        let mut atual: (Vec<String>, f32, f32) = (Vec::new(), 0.0, 0.0);
        for id in ids {
            let Some(t) = diagrama.tabela(&id) else {
                continue;
            };
            let c = caixa(t, &ligacoes, &titulo(t, mostrar_schema));
            if !atual.0.is_empty() && atual.2 + c.altura > ALTURA_COLUNA {
                pilhas.push(std::mem::take(&mut atual));
            }
            atual.0.push(id);
            atual.1 = atual.1.max(c.largura);
            atual.2 += c.altura + ESPACO_Y;
        }
        if !atual.0.is_empty() {
            pilhas.push(atual);
        }
    }
    // As pilhas em faixas: uma cadeia longa não vira uma tira de 400 cards; a largura da
    // faixa sai da área total, para o desenho ficar perto de 16:10
    let area: f32 = pilhas.iter().map(|p| (p.1 + ESPACO_X) * p.2.max(1.0)).sum();
    let faixa = (area * 1.6).sqrt().max(ALTURA_COLUNA * 1.6);
    let (mut x, mut y0, mut alta) = (40.0_f32, 40.0_f32, 0.0_f32);
    let mut direita: f32 = 40.0;
    for (ids, largura, altura) in pilhas {
        if x > 40.0 && x + largura > faixa {
            x = 40.0;
            y0 += alta + ESPACO_Y * 2.0;
            alta = 0.0;
        }
        let mut y = y0;
        for id in ids {
            let Some(t) = diagrama.tabela_mut(&id) else {
                continue;
            };
            let c = caixa(t, &ligacoes, &titulo(t, mostrar_schema));
            t.x = x;
            t.y = y;
            y += c.altura + ESPACO_Y;
        }
        alta = alta.max(altura);
        x += largura + ESPACO_X;
        direita = direita.max(x);
    }
    let mut x = if y0 > 40.0 { direita } else { x };

    // As soltas numa grade à direita (ou sozinhas, se não há ligações)
    if !soltas.is_empty() {
        let por_linha = ((soltas.len() as f32).sqrt().ceil() as usize).max(1);
        let inicio = x;
        let mut y = 40.0_f32;
        let mut maior_linha: f32 = 0.0;
        for (i, id) in soltas.iter().enumerate() {
            if i > 0 && i % por_linha == 0 {
                x = inicio;
                y += maior_linha + ESPACO_Y;
                maior_linha = 0.0;
            }
            let Some(t) = diagrama.tabela_mut(id) else {
                continue;
            };
            let c = caixa(t, &ligacoes, &titulo(t, mostrar_schema));
            t.x = x;
            t.y = y;
            x += c.largura + ESPACO_Y;
            maior_linha = maior_linha.max(c.altura);
        }
    }
}

// O retângulo que contém todos os cards visíveis (para enquadrar e exportar)
pub fn limites(diagrama: &Diagrama) -> Caixa {
    let ligacoes = diagrama.todas_ligacoes();
    let caixas: Vec<Caixa> = diagrama
        .tabelas
        .iter()
        .filter(|t| !t.oculta)
        .map(|t| caixa(t, &ligacoes, &titulo(t, diagrama.opcoes.mostrar_schema)))
        .collect();
    if caixas.is_empty() {
        return Caixa {
            x: 0.0,
            y: 0.0,
            largura: 400.0,
            altura: 300.0,
        };
    }
    let x0 = caixas.iter().map(|c| c.x).fold(f32::MAX, f32::min);
    let y0 = caixas.iter().map(|c| c.y).fold(f32::MAX, f32::min);
    let x1 = caixas
        .iter()
        .map(|c| c.x + c.largura)
        .fold(f32::MIN, f32::max);
    let y1 = caixas
        .iter()
        .map(|c| c.y + c.altura)
        .fold(f32::MIN, f32::max);
    Caixa {
        x: x0,
        y: y0,
        largura: x1 - x0,
        altura: y1 - y0,
    }
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;
    use crate::modulos::banco::modelo::Coluna;

    // Tabela com `id` e os campos
    fn tabela(nome: &str, campos: &[&str]) -> Tabela {
        let mut colunas = vec![Coluna {
            nome: "id".into(),
            tipo: "integer".into(),
            pk: true,
            ..Default::default()
        }];
        colunas.extend(campos.iter().map(|c| Coluna {
            nome: (*c).into(),
            tipo: "integer".into(),
            ..Default::default()
        }));
        Tabela {
            nome: nome.into(),
            colunas,
            ..Default::default()
        }
    }

    #[test]
    fn referenciada_fica_a_esquerda_e_sem_sobrepor() {
        let mut d = Diagrama {
            tabelas: vec![
                tabela("animal", &["lote_id", "nome"]),
                tabela("lote", &["fazenda_id"]),
                tabela("fazenda", &[]),
                tabela("log", &[]),
            ],
            ..Default::default()
        };
        organizar(&mut d);
        let x = |n: &str| d.tabela(n).unwrap().x;
        assert!(x("fazenda") < x("lote") && x("lote") < x("animal"));
        assert!(x("log") > x("animal"), "a solta vai para o fim");
        let l = d.todas_ligacoes();
        let caixas: Vec<Caixa> = d.tabelas.iter().map(|t| caixa(t, &l, &t.nome)).collect();
        for (i, a) in caixas.iter().enumerate() {
            for b in &caixas[i + 1..] {
                let separadas = a.x + a.largura <= b.x
                    || b.x + b.largura <= a.x
                    || a.y + a.altura <= b.y
                    || b.y + b.altura <= a.y;
                assert!(separadas, "cards sobrepostos: {a:?} {b:?}");
            }
        }
    }

    #[test]
    fn ciclo_nao_trava() {
        let mut d = Diagrama {
            tabelas: vec![tabela("a", &["b_id"]), tabela("b", &["a_id"])],
            ..Default::default()
        };
        organizar(&mut d);
        assert!(limites(&d).largura > 0.0);
    }

    #[test]
    fn compacta_mostra_so_chaves() {
        let mut t = tabela("animal", &["lote_id", "nome", "peso"]);
        t.compacta = true;
        let l = vec![Ligacao {
            de: "animal".into(),
            de_colunas: vec!["lote_id".into()],
            ..Default::default()
        }];
        assert_eq!(colunas_visiveis(&t, &l).len(), 2);
    }
}
// #endregion
