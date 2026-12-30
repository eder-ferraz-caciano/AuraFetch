//! Zonas de alerta: polígonos desenhados sobre a imagem, guardados por câmera na pasta de
//! dados. Os pontos são frações do quadro (0 a 1), para valer em qualquer tamanho de tela.

use serde::{Deserialize, Serialize};

use super::saida::Caixa;

// #region Tipos
/// Uma zona: o nome ("Zona 1") e os vértices em frações do quadro.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Zona {
    pub nome: String,
    pub pontos: Vec<(f32, f32)>,
}

/// As zonas de cada câmera (a chave é host e caminho, sem senha).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Zonas {
    pub cameras: Vec<(String, Vec<Zona>)>,
}

/// Quantos pontos, no mínimo, fecham uma zona.
pub const MINIMO_DE_PONTOS: usize = 3;
// #endregion

// #region Geometria
impl Zona {
    // O ponto (em frações do quadro) está dentro do polígono? (o raio para a direita)
    pub fn contem(&self, x: f32, y: f32) -> bool {
        let p = &self.pontos;
        if p.len() < MINIMO_DE_PONTOS {
            return false;
        }
        let mut dentro = false;
        let mut j = p.len() - 1;
        for i in 0..p.len() {
            let ((xi, yi), (xj, yj)) = (p[i], p[j]);
            if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
                dentro = !dentro;
            }
            j = i;
        }
        dentro
    }

    // A caixa (pixels do quadro `largura × altura`) está na zona? Conta o ponto dos pés
    pub fn tem(&self, caixa: &Caixa, largura: u32, altura: u32) -> bool {
        let (x, y) = caixa.pe();
        self.contem(x / largura as f32, y / altura as f32)
    }
}
// #endregion

// #region Gravação
// O arquivo das zonas na pasta de dados
fn arquivo() -> Result<std::path::PathBuf, String> {
    Ok(crate::modulos::http::armazenamento::pasta_dados()?
        .join("deteccao")
        .join("zonas.json"))
}

// As zonas de uma câmera (nenhuma: lista vazia)
pub fn da_camera(chave: &str) -> Vec<Zona> {
    ler()
        .cameras
        .into_iter()
        .find(|(c, _)| c == chave)
        .map(|(_, z)| z)
        .unwrap_or_default()
}

// Grava as zonas de uma câmera (as das outras ficam)
pub fn gravar(chave: &str, zonas: &[Zona]) -> Result<(), String> {
    let mut todas = ler();
    todas.cameras.retain(|(c, _)| c != chave);
    if !zonas.is_empty() {
        todas.cameras.push((chave.to_string(), zonas.to_vec()));
    }
    gravar_todas(&todas)
}

// Grava o arquivo inteiro
fn gravar_todas(todas: &Zonas) -> Result<(), String> {
    let destino = arquivo()?;
    if let Some(pasta) = destino.parent() {
        std::fs::create_dir_all(pasta).map_err(|e| {
            crate::compartilhado::arquivo::erro_gravacao(&e, &pasta.to_string_lossy())
        })?;
    }
    let texto = serde_json::to_string_pretty(todas).map_err(|e| e.to_string())?;
    std::fs::write(&destino, texto)
        .map_err(|e| crate::compartilhado::arquivo::erro_gravacao(&e, &destino.to_string_lossy()))
}

// Regrava as chaves de uma versão antiga, que podiam ter a senha escrita no caminho
pub fn esconder_senhas(esconder: impl Fn(&str) -> String) -> Result<(), String> {
    let mut todas = ler();
    let mut mudou = false;
    for (chave, _) in &mut todas.cameras {
        let limpa = esconder(chave);
        mudou |= limpa != *chave;
        *chave = limpa;
    }
    if mudou { gravar_todas(&todas) } else { Ok(()) }
}

// Todas as zonas gravadas (arquivo ausente ou ruim: nenhuma)
fn ler() -> Zonas {
    arquivo()
        .ok()
        .and_then(|a| std::fs::read_to_string(a).ok())
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    // Um quadrado no meio: dentro, fora e o pé da caixa decide
    #[test]
    fn ponto_e_caixa_na_zona() {
        let z = Zona {
            nome: "Portão".into(),
            pontos: vec![(0.25, 0.25), (0.75, 0.25), (0.75, 0.75), (0.25, 0.75)],
        };
        assert!(z.contem(0.5, 0.5));
        assert!(!z.contem(0.1, 0.5));
        // A cabeça fora da zona, os pés dentro: conta
        let c = Caixa {
            classe: 0,
            confianca: 0.9,
            x1: 90.0,
            y1: 10.0,
            x2: 110.0,
            y2: 140.0,
        };
        assert!(z.tem(&c, 200, 200));
        // Os pés fora (abaixo da zona): não conta
        let fora = Caixa { y2: 190.0, ..c };
        assert!(!z.tem(&fora, 200, 200));
        // Menos de três pontos não é zona
        assert!(
            !Zona {
                nome: "x".into(),
                pontos: vec![(0.0, 0.0), (1.0, 1.0)]
            }
            .contem(0.5, 0.5)
        );
    }
}
// #endregion
