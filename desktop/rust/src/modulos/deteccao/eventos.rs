//! O histórico dos alertas: cada evento com a miniatura (JPEG do recorte em volta do
//! objeto) na pasta de dados, em `deteccao/eventos/`. Nunca no repositório. A pasta tem
//! limite de espaço e de idade: os mais velhos saem sozinhos.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::saida::Caixa;

// #region Tipos
/// Um evento gravado.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Evento {
    /// Segundos desde 1970.
    pub quando: i64,
    pub frase: String,
    /// O nome do arquivo da miniatura, dentro da pasta dos eventos.
    pub miniatura: String,
}

/// O limite de espaço das miniaturas (100 MB).
pub const LIMITE_BYTES: u64 = 100 * 1024 * 1024;
/// A idade máxima de um evento (30 dias).
pub const LIMITE_DIAS: i64 = 30;
/// A largura máxima da miniatura.
const LARGURA_MINIATURA: u32 = 320;
// #endregion

// #region Caminhos
// A pasta dos eventos na pasta de dados
pub fn pasta() -> Result<PathBuf, String> {
    Ok(crate::modulos::http::armazenamento::pasta_dados()?
        .join("deteccao")
        .join("eventos"))
}
// #endregion

// #region Gravação
// Grava o evento com a miniatura do recorte (a caixa e uma folga em volta) e limpa a pasta
pub fn gravar(
    pasta: &Path,
    frase: &str,
    quando: i64,
    rgba: &[u8],
    largura: u32,
    altura: u32,
    caixa: &Caixa,
) -> Result<Evento, String> {
    std::fs::create_dir_all(pasta)
        .map_err(|e| crate::compartilhado::arquivo::erro_gravacao(&e, &pasta.to_string_lossy()))?;
    let jpeg = miniatura(rgba, largura, altura, caixa)?;
    let nome = format!("{quando}-{}.jpg", uuid::Uuid::new_v4().simple());
    let destino = pasta.join(&nome);
    std::fs::write(&destino, jpeg).map_err(|e| {
        crate::compartilhado::arquivo::erro_gravacao(&e, &destino.to_string_lossy())
    })?;
    let evento = Evento {
        quando,
        frase: frase.to_string(),
        miniatura: nome,
    };
    let mut lista = listar(pasta);
    lista.push(evento.clone());
    gravar_lista(pasta, &lista)?;
    limpar(pasta, quando)?;
    Ok(evento)
}

// O recorte em volta da caixa (50% de folga), reduzido a no máximo 320 de largura, em JPEG
pub fn miniatura(rgba: &[u8], largura: u32, altura: u32, caixa: &Caixa) -> Result<Vec<u8>, String> {
    let (w, h) = (caixa.x2 - caixa.x1, caixa.y2 - caixa.y1);
    let x1 = (caixa.x1 - w * 0.5).max(0.0) as u32;
    let y1 = (caixa.y1 - h * 0.25).max(0.0) as u32;
    let x2 = ((caixa.x2 + w * 0.5) as u32).clamp(x1 + 1, largura);
    let y2 = ((caixa.y2 + h * 0.25) as u32).clamp(y1 + 1, altura);
    let imagem = image::RgbaImage::from_raw(largura, altura, rgba.to_vec())
        .ok_or("O quadro não tem o tamanho que diz.")?;
    let recorte = image::imageops::crop_imm(&imagem, x1, y1, x2 - x1, y2 - y1).to_image();
    let (rw, rh) = recorte.dimensions();
    let escala = (LARGURA_MINIATURA as f32 / rw as f32).min(1.0);
    let menor = image::imageops::resize(
        &recorte,
        ((rw as f32 * escala) as u32).max(1),
        ((rh as f32 * escala) as u32).max(1),
        image::imageops::FilterType::Triangle,
    );
    jpeg(&image::DynamicImage::ImageRgba8(menor).to_rgb8(), 80)
}

// Uma imagem RGB em JPEG
pub fn jpeg(rgb: &image::RgbImage, qualidade: u8) -> Result<Vec<u8>, String> {
    let mut saida = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut saida, qualidade)
        .encode_image(rgb)
        .map_err(|e| format!("JPEG: {e}"))?;
    Ok(saida)
}
// #endregion

// #region Lista
// Os eventos gravados, do mais velho para o mais novo (sem arquivo: nenhum)
pub fn listar(pasta: &Path) -> Vec<Evento> {
    std::fs::read_to_string(pasta.join("eventos.json"))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

// Grava a lista dos eventos
fn gravar_lista(pasta: &Path, lista: &[Evento]) -> Result<(), String> {
    let destino = pasta.join("eventos.json");
    let texto = serde_json::to_string_pretty(lista).map_err(|e| e.to_string())?;
    std::fs::write(&destino, texto)
        .map_err(|e| crate::compartilhado::arquivo::erro_gravacao(&e, &destino.to_string_lossy()))
}

// Tira os eventos velhos (mais de 30 dias) e, passando de 100 MB, os mais antigos
pub fn limpar(pasta: &Path, agora: i64) -> Result<usize, String> {
    limpar_com(pasta, agora, LIMITE_BYTES, LIMITE_DIAS)
}

// A limpeza com os limites dados (os testes usam limites pequenos)
pub fn limpar_com(pasta: &Path, agora: i64, bytes: u64, dias: i64) -> Result<usize, String> {
    let mut lista = listar(pasta);
    let antes = lista.len();
    let tamanho = |e: &Evento| std::fs::metadata(pasta.join(&e.miniatura)).map_or(0, |m| m.len());
    lista.retain(|e| {
        let fica = agora - e.quando <= dias * 86_400;
        if !fica {
            std::fs::remove_file(pasta.join(&e.miniatura)).ok();
        }
        fica
    });
    let mut total: u64 = lista.iter().map(tamanho).sum();
    while total > bytes && !lista.is_empty() {
        let velho = lista.remove(0);
        total = total.saturating_sub(tamanho(&velho));
        std::fs::remove_file(pasta.join(&velho.miniatura)).ok();
    }
    if lista.len() != antes {
        gravar_lista(pasta, &lista)?;
    }
    Ok(antes - lista.len())
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    // Uma pasta de teste vazia
    fn pasta_teste(nome: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("af-eventos-{nome}-{}", std::process::id()));
        std::fs::remove_dir_all(&p).ok();
        p
    }

    // Grava evento com miniatura JPEG; a limpeza tira o velho e respeita o limite de espaço
    #[test]
    fn grava_e_limpa() {
        let pasta = pasta_teste("limpa");
        let (l, a) = (64u32, 48u32);
        let rgba: Vec<u8> = (0..l * a)
            .flat_map(|i| [(i % 255) as u8, 80, 160, 255])
            .collect();
        let caixa = Caixa {
            classe: 0,
            confianca: 0.9,
            x1: 10.0,
            y1: 10.0,
            x2: 30.0,
            y2: 40.0,
        };
        let velho = gravar(&pasta, "Pessoa na imagem (90%)", 0, &rgba, l, a, &caixa).unwrap();
        let bytes = std::fs::read(pasta.join(&velho.miniatura)).unwrap();
        assert_eq!(&bytes[..2], &[0xFF, 0xD8]);
        // 31 dias depois: o velho sai na gravação do novo
        let novo = gravar(&pasta, "Pessoa", 31 * 86_400, &rgba, l, a, &caixa).unwrap();
        let lista = listar(&pasta);
        assert_eq!(lista, vec![novo.clone()]);
        assert!(!pasta.join(&velho.miniatura).exists());
        // Limite de 1 byte: tudo sai
        assert_eq!(limpar_com(&pasta, 31 * 86_400, 1, 30).unwrap(), 1);
        assert!(listar(&pasta).is_empty());
        std::fs::remove_dir_all(&pasta).ok();
    }
}
// #endregion
