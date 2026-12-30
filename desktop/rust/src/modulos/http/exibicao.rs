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
        "pdf" | "binary" | "audio" | "video" if !r.corpo.is_empty() => format!(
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
