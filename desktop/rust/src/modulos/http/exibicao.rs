//! Como a coleção e a resposta aparecem na tela: os nós da árvore (com o caminho de índices
//! de cada id) e o texto da resposta (JSON formatado, tamanho legível, status).

use aylis::controls::TreeNode;

use super::envio::Resposta;
use super::modelo::No;

// #region Árvore
/// Um nó da árvore e o caminho de índices até ele (o TreeView fala em caminhos).
pub type Caminhos = Vec<(Vec<usize>, String)>;

// Os nós do TreeView e o caminho de cada id
pub fn arvore(nos: &[No]) -> (Vec<TreeNode>, Caminhos) {
    let mut caminhos = Vec::new();
    let arvore = ramos(nos, &mut Vec::new(), &mut caminhos);
    (arvore, caminhos)
}

// A árvore só com o que casa com a busca (nome ou URL, sem diferenciar maiúsculas): os pais
// de quem casa ficam, abertos; busca vazia devolve a árvore toda
pub fn arvore_filtrada(nos: &[No], busca: &str) -> (Vec<TreeNode>, Caminhos) {
    let busca = busca.trim().to_lowercase();
    if busca.is_empty() {
        return arvore(nos);
    }
    arvore(&filtrar(nos, &busca))
}

// Os nós que casam (ou têm descendente que casa), com os ramos abertos
fn filtrar(nos: &[No], busca: &str) -> Vec<No> {
    nos.iter()
        .filter_map(|no| {
            let casa = no.name.to_lowercase().contains(busca)
                || no.request.as_ref().is_some_and(|r| r.url.to_lowercase().contains(busca));
            let filhos = no.children.as_deref().map(|f| filtrar(f, busca)).unwrap_or_default();
            if !casa && filhos.is_empty() {
                return None;
            }
            let mut copia = no.clone();
            if !filhos.is_empty() {
                copia.children = Some(filhos);
                copia.expanded = Some(true);
            } else if !casa {
                copia.children = Some(Vec::new());
            }
            Some(copia)
        })
        .collect()
}

// Monta um nível da árvore
fn ramos(nos: &[No], prefixo: &mut Vec<usize>, caminhos: &mut Caminhos) -> Vec<TreeNode> {
    nos.iter()
        .enumerate()
        .map(|(i, no)| {
            prefixo.push(i);
            caminhos.push((prefixo.clone(), no.id.clone()));
            let filhos = no
                .children
                .as_deref()
                .map(|f| ramos(f, prefixo, caminhos))
                .unwrap_or_default();
            prefixo.pop();
            let (icone, texto) = match no.tipo.as_str() {
                "workspace" => ("material:workspaces", no.name.clone()),
                "folder" => ("material:folder", no.name.clone()),
                _ => {
                    let metodo = no.request.as_ref().map_or("GET", |r| r.method.as_str());
                    (
                        "material:swap_horiz",
                        format!("{metodo}  {}", nome_ou_padrao(&no.name)),
                    )
                }
            };
            let mut ramo = TreeNode::new(texto).with_icon(icone).with_children(filhos);
            ramo.data = no.id.clone();
            ramo.expanded = no.expanded.unwrap_or(no.tipo == "workspace");
            ramo
        })
        .collect()
}

// O caminho de índices de um id
pub fn caminho_de(caminhos: &Caminhos, id: &str) -> Option<Vec<usize>> {
    caminhos
        .iter()
        .find(|(_, i)| i == id)
        .map(|(c, _)| c.clone())
}

// O id de um caminho de índices
pub fn id_de(caminhos: &Caminhos, caminho: &[usize]) -> Option<String> {
    caminhos
        .iter()
        .find(|(c, _)| c == caminho)
        .map(|(_, i)| i.clone())
}

// Um nome vazio aparece como "(sem nome)"
fn nome_ou_padrao(nome: &str) -> &str {
    if nome.trim().is_empty() {
        "(sem nome)"
    } else {
        nome
    }
}
// #endregion

// #region Resposta
/// Maior texto mostrado no editor (o resto vai no Copiar/Salvar).
pub const LIMITE_TELA: usize = 2_000_000;

// A linha de status: "200 OK · 123 ms · 1,2 KB"
pub fn status(r: &Resposta) -> String {
    let marca = match r.status {
        200..=299 => "✔",
        300..=399 => "↪",
        _ => "✖",
    };
    let texto = if r.status_texto.is_empty() {
        String::new()
    } else {
        format!(" {}", r.status_texto)
    };
    let cortado = if r.cortado { " (cortado em 50 MB)" } else { "" };
    format!(
        "{marca} {}{texto} · {} · {}{cortado}",
        r.status,
        tempo(r.tempo_us.max(r.tempo_ms * 1000)),
        tamanho(r.corpo.len())
    )
}

// O tempo da resposta: abaixo de 10 ms com uma casa ("0,4 ms"), acima em ms inteiros
pub fn tempo(us: u128) -> String {
    if us < 10_000 {
        format!("{:.1} ms", us as f64 / 1000.0).replace('.', ",")
    } else {
        format!("{} ms", us / 1000)
    }
}

// O corpo para o editor: JSON formatado, texto no charset declarado, binário em hex
pub fn corpo(r: &Resposta) -> String {
    let texto = match r.tipo {
        "json" => serde_json::from_slice::<serde_json::Value>(&r.corpo)
            .ok()
            .and_then(|v| serde_json::to_string_pretty(&v).ok())
            .unwrap_or_else(|| texto_do_corpo(r)),
        "image" => format!(
            "(imagem {}, {})",
            tipo_curto(&r.content_type),
            tamanho(r.corpo.len())
        ),
        "pdf" if !r.corpo.is_empty() => format!(
            "({}, {}: o Aylis não desenha PDF; use Abrir no visualizador ou Salvar…)\n\n{}",
            resumo_pdf(&r.corpo),
            tamanho(r.corpo.len()),
            hex(&r.corpo, LIMITE_HEX)
        ),
        "binary" | "audio" | "video" if !r.corpo.is_empty() => format!(
            "(conteúdo binário {}, {}: use Salvar… para guardar o arquivo ou Abrir para ver no app do sistema)\n\n{}",
            tipo_curto(&r.content_type),
            tamanho(r.corpo.len()),
            hex(&r.corpo, LIMITE_HEX)
        ),
        _ if r.corpo.is_empty() => "(sem corpo)".to_string(),
        _ => texto_do_corpo(r),
    };
    cortar(texto)
}

/// Quantos bytes o hex mostra.
pub const LIMITE_HEX: usize = 4096;

// O texto pelo charset do Content-Type (sem charset: UTF-8, com BOM respeitado)
pub fn texto_do_corpo(r: &Resposta) -> String {
    let rotulo = r
        .content_type
        .split(';')
        .filter_map(|p| p.trim().split_once('='))
        .find(|(k, _)| k.trim().eq_ignore_ascii_case("charset"))
        .map(|(_, v)| v.trim().trim_matches('"').to_string());
    let codificacao = rotulo
        .as_deref()
        .and_then(|c| encoding_rs::Encoding::for_label(c.as_bytes()))
        .unwrap_or(encoding_rs::UTF_8);
    let (texto, _, _) = codificacao.decode(&r.corpo);
    texto.into_owned()
}

// Hex com deslocamento e ASCII ("00000000  89 50 4e 47 …  |.PNG|"), até `limite` bytes
pub fn hex(bytes: &[u8], limite: usize) -> String {
    let mut saida = String::new();
    for (i, linha) in bytes[..bytes.len().min(limite)].chunks(16).enumerate() {
        let mut numeros = String::new();
        for (j, b) in linha.iter().enumerate() {
            numeros.push_str(&format!("{b:02x} "));
            if j == 7 {
                numeros.push(' ');
            }
        }
        let ascii: String = linha
            .iter()
            .map(|&b| {
                if (0x20..0x7f).contains(&b) {
                    b as char
                } else {
                    '.'
                }
            })
            .collect();
        saida.push_str(&format!("{:08x}  {numeros:<49} |{ascii}|\n", i * 16));
    }
    if bytes.len() > limite {
        saida.push_str(&format!(
            "… (mostrando {} de {})",
            tamanho(limite),
            tamanho(bytes.len())
        ));
    }
    saida
}

// A sintaxe do editor para o tipo da resposta
pub fn sintaxe(r: &Resposta) -> &'static str {
    match r.tipo {
        "json" => "json",
        "html" => "html",
        _ if r.content_type.contains("xml") => "xml",
        _ => "",
    }
}

// Os headers, um por linha
pub fn headers(r: &Resposta) -> String {
    r.headers
        .iter()
        .map(|(k, v)| format!("{k}: {v}"))
        .collect::<Vec<_>>()
        .join("\n")
}

// Tamanho legível (B, KB, MB) com vírgula decimal
pub fn tamanho(bytes: usize) -> String {
    let b = bytes as f64;
    if b < 1024.0 {
        format!("{bytes} B")
    } else if b < 1024.0 * 1024.0 {
        format!("{:.1} KB", b / 1024.0).replace('.', ",")
    } else {
        format!("{:.1} MB", b / 1024.0 / 1024.0).replace('.', ",")
    }
}

// A extensão sugerida para salvar a resposta (pelo Content-Type; sem ele, pelo tipo visto)
pub fn extensao(r: &Resposta) -> &'static str {
    let pelo_tipo = super::mime::extensao(&r.content_type);
    if pelo_tipo != "bin" {
        return pelo_tipo;
    }
    match r.tipo {
        "json" => "json",
        "html" => "html",
        "text" => "txt",
        _ => super::mime::por_assinatura(&r.corpo).map_or("bin", super::mime::extensao),
    }
}

// "image/png; charset=x" → "image/png"
fn tipo_curto(content_type: &str) -> &str {
    let t = content_type.split(';').next().unwrap_or("").trim();
    if t.is_empty() { "sem tipo" } else { t }
}

// Corta o texto no limite da tela, por caractere
fn cortar(texto: String) -> String {
    if texto.len() <= LIMITE_TELA {
        return texto;
    }
    let mut fim = LIMITE_TELA;
    while !texto.is_char_boundary(fim) {
        fim -= 1;
    }
    format!(
        "{}\n\n… (mostrando {} de {}; o Copiar e o Salvar levam tudo)",
        &texto[..fim],
        tamanho(fim),
        tamanho(texto.len())
    )
}
// #endregion

// #region Testes

// #region Prévia de HTML e PDF
// O HTML como texto, sem rodar nada: tira script/style/head, quebra linha nos blocos, marca
// itens de lista e títulos, mostra o destino dos links e decodifica as entidades comuns
pub fn html_texto(html: &str) -> String {
    let mut saida = String::new();
    let mut resto = html;
    let mut pular_ate: Option<String> = None;
    let mut link: Option<String> = None;
    while let Some(i) = resto.find('<') {
        if pular_ate.is_none() {
            saida.push_str(&resto[..i]);
        }
        let Some(f) = resto[i..].find('>') else {
            resto = "";
            break;
        };
        let tag = &resto[i + 1..i + f];
        resto = &resto[i + f + 1..];
        let fecha = tag.starts_with('/');
        let nome: String = tag
            .trim_start_matches('/')
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric())
            .collect::<String>()
            .to_ascii_lowercase();
        if let Some(fim) = &pular_ate {
            if fecha && &nome == fim {
                pular_ate = None;
            }
            continue;
        }
        if tag.starts_with("!--") {
            if let Some(f) = resto.find("-->") {
                resto = &resto[f + 3..];
            }
            continue;
        }
        match nome.as_str() {
            "script" | "style" | "head" | "noscript" | "template" | "svg" if !fecha => {
                pular_ate = Some(nome)
            }
            "br" => saida.push('\n'),
            "li" if !fecha => saida.push_str("\n• "),
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => saida.push_str(if fecha { "\n\n" } else { "\n\n# " }),
            "p" | "div" | "section" | "article" | "header" | "footer" | "main" | "nav" | "ul" | "ol"
            | "table" | "form" | "blockquote" | "pre" | "hr" => saida.push('\n'),
            "tr" => saida.push('\n'),
            "td" | "th" if !fecha => saida.push_str(" | "),
            "img" => {
                if let Some(alt) = atributo(tag, "alt").filter(|a| !a.is_empty()) {
                    saida.push_str(&format!("[imagem: {alt}]"));
                }
            }
            "a" if !fecha => link = atributo(tag, "href"),
            "a" => {
                if let Some(href) = link.take().filter(|h| !h.starts_with('#') && !h.is_empty()) {
                    saida.push_str(&format!(" ({href})"));
                }
            }
            _ => {}
        }
    }
    if pular_ate.is_none() {
        saida.push_str(resto);
    }
    // Entidades e espaços: cada linha com espaços únicos, no máximo uma linha em branco
    let texto = entidades(&saida);
    let mut linhas: Vec<String> = Vec::new();
    for linha in texto.lines() {
        let limpa = linha.split_whitespace().collect::<Vec<_>>().join(" ");
        if limpa.is_empty() && linhas.last().is_none_or(|l| l.is_empty()) {
            continue;
        }
        linhas.push(limpa);
    }
    linhas.join("\n").trim().to_string()
}

// O valor de um atributo de uma tag (entre aspas duplas ou simples)
fn atributo(tag: &str, nome: &str) -> Option<String> {
    let minusculo = tag.to_ascii_lowercase();
    let i = minusculo.find(&format!("{nome}="))? + nome.len() + 1;
    let resto = &tag[i..];
    let aspas = resto.chars().next()?;
    if aspas == '"' || aspas == '\'' {
        let f = resto[1..].find(aspas)?;
        Some(entidades(&resto[1..1 + f]))
    } else {
        Some(resto.split_whitespace().next()?.trim_end_matches('/').to_string())
    }
}

// As entidades HTML mais comuns e as numéricas
fn entidades(texto: &str) -> String {
    let mut saida = String::with_capacity(texto.len());
    let mut resto = texto;
    while let Some(i) = resto.find('&') {
        saida.push_str(&resto[..i]);
        let depois = &resto[i + 1..];
        let fim = depois.find(';').filter(|f| *f <= 10);
        let trocado = fim.and_then(|f| {
            let nome = &depois[..f];
            let c = match nome {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" | "#39" => Some('\''),
                "nbsp" => Some(' '),
                "copy" => Some('©'),
                "mdash" => Some('—'),
                "hellip" => Some('…'),
                "laquo" => Some('«'),
                "raquo" => Some('»'),
                "euro" => Some('€'),
                "reg" => Some('®'),
                "trade" => Some('™'),
                "deg" => Some('°'),
                "ordm" => Some('º'),
                "ordf" => Some('ª'),
                _ if acento(nome).is_some() => acento(nome),
                "ndash" => Some('–'),
                _ => nome
                    .strip_prefix("#x")
                    .or_else(|| nome.strip_prefix("#X"))
                    .and_then(|h| u32::from_str_radix(h, 16).ok())
                    .or_else(|| nome.strip_prefix('#').and_then(|d| d.parse().ok()))
                    .and_then(char::from_u32),
            }?;
            Some((c, f))
        });
        match trocado {
            Some((c, f)) => {
                saida.push(c);
                resto = &depois[f + 1..];
            }
            None => {
                saida.push('&');
                resto = depois;
            }
        }
    }
    saida.push_str(resto);
    saida
}

// &aacute;, &Ccedil;, &atilde;...: a letra com o acento (as do português e do espanhol)
fn acento(nome: &str) -> Option<char> {
    let (letra, marca) = nome.split_at(nome.char_indices().nth(1)?.0);
    let tabela: &[(&str, &str)] = &[
        ("acute", "aeiouyAEIOUY|áéíóúýÁÉÍÓÚÝ"),
        ("grave", "aeiouAEIOU|àèìòùÀÈÌÒÙ"),
        ("circ", "aeiouAEIOU|âêîôûÂÊÎÔÛ"),
        ("tilde", "anoANO|ãñõÃÑÕ"),
        ("uml", "aeiouAEIOU|äëïöüÄËÏÖÜ"),
        ("cedil", "cC|çÇ"),
    ];
    let (_, letras) = tabela.iter().find(|(m, _)| *m == marca)?;
    let (de, para) = letras.split_once('|')?;
    let i = de.chars().position(|c| letra.starts_with(c))?;
    para.chars().nth(i)
}

// O resumo de um PDF sem biblioteca de PDF: versão, páginas e título (quando estão à vista)
pub fn resumo_pdf(bytes: &[u8]) -> String {
    let texto = String::from_utf8_lossy(bytes);
    let versao = texto
        .strip_prefix("%PDF-")
        .map(|r| r.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect::<String>())
        .filter(|v| !v.is_empty());
    let paginas = texto
        .match_indices("/Type")
        .filter(|(i, _)| {
            let depois = texto[i + 5..].trim_start();
            depois.starts_with("/Page") && !depois.starts_with("/Pages")
        })
        .count();
    let titulo = texto.find("/Title").and_then(|i| {
        let resto = texto[i + 6..].trim_start();
        let resto = resto.strip_prefix('(')?;
        let f = resto.find(')')?;
        let t = resto[..f].trim();
        (!t.is_empty() && t.chars().all(|c| !c.is_control())).then(|| t.to_string())
    });
    let mut partes = vec![match versao {
        Some(v) => format!("PDF {v}"),
        None => "PDF".to_string(),
    }];
    if paginas > 0 {
        partes.push(format!("{paginas} página{}", if paginas == 1 { "" } else { "s" }));
    }
    if let Some(t) = titulo {
        partes.push(format!("título \"{}\"", crate::compartilhado::texto::valor(&t)));
    }
    partes.join(" · ")
}
// #endregion

#[cfg(test)]
mod testes {
    use super::*;
    use crate::modulos::http::modelo::*;

    #[test]
    fn arvore_com_caminhos() {
        let mut w = novo_workspace("W");
        let mut p = nova_pasta("P");
        let mut r = nova_requisicao("Listar");
        r.request.as_mut().unwrap().method = "POST".into();
        let rid = r.id.clone();
        p.children = Some(vec![r]);
        w.children = Some(vec![p]);
        let (nos, caminhos) = arvore(&[w]);
        assert_eq!(nos[0].children[0].children[0].text, "POST  Listar");
        assert_eq!(caminho_de(&caminhos, &rid), Some(vec![0, 0, 0]));
        assert_eq!(id_de(&caminhos, &[0, 0, 0]), Some(rid));
    }

    // Respostas locais mostram a fração do milissegundo, não "0 ms"
    #[test]
    fn tempo_abaixo_de_1_ms() {
        assert_eq!(tempo(400), "0,4 ms");
        assert_eq!(tempo(3_250), "3,2 ms");
        assert_eq!(tempo(12_000), "12 ms");
    }

    #[test]
    fn resposta_legivel() {
        let r = Resposta {
            status: 200,
            status_texto: "OK".into(),
            tempo_ms: 12,
            tempo_us: 12_000,
            headers: vec![("a".into(), "1".into())],
            content_type: "application/json".into(),
            corpo: b"{\"b\":1,\"a\":12345678901234567890}".to_vec(),
            tipo: "json",
            cortado: false,
            cookies: None,
        };
        assert_eq!(status(&r), "✔ 200 OK · 12 ms · 32 B");
        assert_eq!(
            corpo(&r),
            "{\n  \"b\": 1,\n  \"a\": 12345678901234567890\n}"
        );
        assert_eq!(tamanho(1536), "1,5 KB");
        let grande = cortar("ç".repeat(LIMITE_TELA));
        assert!(grande.contains("mostrando"));
    }
}
// #endregion

#[cfg(test)]
mod testes_previa {
    use super::*;

    // HTML vira texto legível, sem script nem style
    #[test]
    fn html_vira_texto() {
        let html = "<html><head><title>t</title><style>p{}</style></head><body><h1>Olá &amp; bem-vindo</h1>\
            <p>Um <b>teste</b> com <a href=\"https://exemplo.com\">link</a>.</p><script>alert(1)</script>\
            <ul><li>um</li><li>dois &#233; &aacute;&Ccedil;&atilde;</li></ul><!-- nada --><img src=x alt=\"logo\"></body></html>";
        assert_eq!(
            html_texto(html),
            "# Olá & bem-vindo\n\nUm teste com link (https://exemplo.com).\n\n• um\n• dois é áÇã\n[imagem: logo]"
        );
        assert!(!html_texto("<script>x</script>oi").contains('x'));
    }

    // Resumo do PDF: versão, páginas e título
    #[test]
    fn resumo_do_pdf() {
        let pdf = b"%PDF-1.7\n1 0 obj << /Type /Catalog /Pages 2 0 R >>\n2 0 obj << /Type /Pages /Count 2 >>\n\
            3 0 obj << /Type /Page >>\n4 0 obj << /Type/Page >>\n5 0 obj << /Title (Fatura ficticia) >>";
        assert_eq!(resumo_pdf(pdf), "PDF 1.7 · 2 páginas · título \"Fatura ficticia\"");
        assert_eq!(resumo_pdf(b"lixo"), "PDF");
    }
}

