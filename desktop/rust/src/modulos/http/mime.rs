//! Tipos MIME: pela extensão do arquivo (partes do form-data e corpo binário), pela
//! assinatura dos bytes (resposta sem Content-Type ou com octet-stream) e a extensão
//! sugerida para salvar uma resposta.

// #region Tabela
/// Extensão → tipo MIME (as extensões em minúsculas).
const TABELA: &[(&str, &str)] = &[
    ("png", "image/png"),
    ("jpg", "image/jpeg"),
    ("jpeg", "image/jpeg"),
    ("gif", "image/gif"),
    ("webp", "image/webp"),
    ("bmp", "image/bmp"),
    ("ico", "image/x-icon"),
    ("tif", "image/tiff"),
    ("tiff", "image/tiff"),
    ("avif", "image/avif"),
    ("svg", "image/svg+xml"),
    ("pdf", "application/pdf"),
    ("json", "application/json"),
    ("xml", "application/xml"),
    ("zip", "application/zip"),
    ("gz", "application/gzip"),
    ("tar", "application/x-tar"),
    ("7z", "application/x-7z-compressed"),
    ("rar", "application/vnd.rar"),
    (
        "xlsx",
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
    ),
    (
        "docx",
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
    ),
    (
        "pptx",
        "application/vnd.openxmlformats-officedocument.presentationml.presentation",
    ),
    ("xls", "application/vnd.ms-excel"),
    ("doc", "application/msword"),
    ("ppt", "application/vnd.ms-powerpoint"),
    ("odt", "application/vnd.oasis.opendocument.text"),
    ("ods", "application/vnd.oasis.opendocument.spreadsheet"),
    ("html", "text/html"),
    ("htm", "text/html"),
    ("css", "text/css"),
    ("js", "text/javascript"),
    ("mjs", "text/javascript"),
    ("csv", "text/csv"),
    ("txt", "text/plain"),
    ("md", "text/markdown"),
    ("yaml", "application/yaml"),
    ("yml", "application/yaml"),
    ("wasm", "application/wasm"),
    ("mp3", "audio/mpeg"),
    ("wav", "audio/wav"),
    ("ogg", "audio/ogg"),
    ("oga", "audio/ogg"),
    ("opus", "audio/opus"),
    ("flac", "audio/flac"),
    ("m4a", "audio/mp4"),
    ("aac", "audio/aac"),
    ("mp4", "video/mp4"),
    ("webm", "video/webm"),
    ("mkv", "video/x-matroska"),
    ("mov", "video/quicktime"),
    ("avi", "video/x-msvideo"),
    ("woff", "font/woff"),
    ("woff2", "font/woff2"),
    ("ttf", "font/ttf"),
    ("otf", "font/otf"),
    ("bin", "application/octet-stream"),
];

/// O tipo de quando não se sabe.
pub const GENERICO: &str = "application/octet-stream";
// #endregion

// #region Consultas
// O tipo pela extensão do nome ("foto.PNG" → image/png); sem extensão conhecida, octet-stream
pub fn por_nome(nome: &str) -> &'static str {
    let Some((_, ext)) = nome.rsplit_once('.') else {
        return GENERICO;
    };
    let ext = ext.to_ascii_lowercase();
    TABELA
        .iter()
        .find(|(e, _)| *e == ext)
        .map_or(GENERICO, |(_, t)| t)
}

// O tipo pelos primeiros bytes (as assinaturas mais comuns)
pub fn por_assinatura(b: &[u8]) -> Option<&'static str> {
    let comeca = |p: &[u8]| b.starts_with(p);
    Some(if comeca(b"\x89PNG\r\n\x1a\n") {
        "image/png"
    } else if comeca(b"\xff\xd8\xff") {
        "image/jpeg"
    } else if comeca(b"GIF87a") || comeca(b"GIF89a") {
        "image/gif"
    } else if b.len() >= 12 && &b[..4] == b"RIFF" && &b[8..12] == b"WEBP" {
        "image/webp"
    } else if b.len() >= 12 && &b[..4] == b"RIFF" && &b[8..12] == b"WAVE" {
        "audio/wav"
    } else if comeca(b"BM") && b.len() > 14 {
        "image/bmp"
    } else if comeca(b"%PDF-") {
        "application/pdf"
    } else if comeca(b"PK\x03\x04") {
        "application/zip"
    } else if comeca(b"\x1f\x8b") {
        "application/gzip"
    } else if comeca(b"ID3") || (b.len() > 1 && b[0] == 0xff && b[1] & 0xe0 == 0xe0) {
        "audio/mpeg"
    } else if comeca(b"OggS") {
        "audio/ogg"
    } else if comeca(b"fLaC") {
        "audio/flac"
    } else if b.len() >= 12 && &b[4..8] == b"ftyp" {
        "video/mp4"
    } else if comeca(b"\x1a\x45\xdf\xa3") {
        "video/webm"
    } else {
        return None;
    })
}

// A extensão para salvar um tipo ("image/png; x" → png); sem tipo conhecido, bin
pub fn extensao(content_type: &str) -> &'static str {
    let t = content_type
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    if t.ends_with("+json") {
        return "json";
    }
    if t.ends_with("+xml") && t != "image/svg+xml" {
        return "xml";
    }
    // A primeira extensão da tabela com esse tipo (jpg antes de jpeg, html antes de htm)
    TABELA
        .iter()
        .find(|(_, m)| *m == t)
        .map(|(e, _)| *e)
        .or(match t.as_str() {
            "image/jpg" | "image/pjpeg" => Some("jpg"),
            "text/xml" => Some("xml"),
            "application/javascript" | "application/x-javascript" => Some("js"),
            "audio/mp3" | "audio/x-mpeg" => Some("mp3"),
            "audio/x-wav" | "audio/wave" => Some("wav"),
            "application/x-gzip" => Some("gz"),
            "application/x-zip-compressed" => Some("zip"),
            _ => None,
        })
        .unwrap_or("bin")
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn nome_vira_tipo() {
        assert_eq!(por_nome("foto.PNG"), "image/png");
        assert_eq!(por_nome("/tmp/a b/relatorio.pdf"), "application/pdf");
        assert_eq!(por_nome("sem_extensao"), GENERICO);
        assert_eq!(por_nome("x.desconhecida"), GENERICO);
    }

    #[test]
    fn assinatura_reconhece() {
        assert_eq!(por_assinatura(b"\x89PNG\r\n\x1a\n...."), Some("image/png"));
        assert_eq!(por_assinatura(b"%PDF-1.7"), Some("application/pdf"));
        assert_eq!(por_assinatura(b"RIFF\0\0\0\0WAVEfmt "), Some("audio/wav"));
        assert_eq!(por_assinatura(b"{\"a\":1}"), None);
    }

    #[test]
    fn extensao_do_tipo() {
        assert_eq!(extensao("image/jpeg"), "jpg");
        assert_eq!(extensao("IMAGE/PNG; q=1"), "png");
        assert_eq!(extensao("application/problem+json"), "json");
        assert_eq!(extensao("image/svg+xml"), "svg");
        assert_eq!(extensao("audio/mpeg"), "mp3");
        assert_eq!(extensao("application/x-coisa"), "bin");
    }
}
// #endregion
