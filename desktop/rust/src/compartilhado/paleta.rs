//! Os comandos da paleta (Ctrl+K): uma entrada por ferramenta, com o id "categoria.aba".

// #region Comandos
/// Título e descrição de cada destino do trilho, na ordem dos itens.
pub const CABECALHOS: [(&str, &str); 12] = [
    (
        "Diagram",
        "Mapa da arquitetura de um projeto local: pastas, arquivos e dependências",
    ),
    (
        "Ingest",
        "Um texto único do projeto para colar num LLM, com o RESUMO.md",
    ),
    (
        "RTSP",
        "Câmeras IP: vídeo ao vivo, foto, MJPEG, PTZ ONVIF e zoom digital",
    ),
    ("Rede", "Ping, porta TCP, DNS e o seu IP público"),
    (
        "Texto e dados",
        "Codificar, hash, JSON ↔ YAML, diff e regex",
    ),
    ("Geradores", "UUID, senhas e QR Code / códigos de barras"),
    ("Validação", "CPF/CNPJ, JWT e expressões cron"),
    (
        "Etiquetas",
        "Editor e prévia de etiquetas ZPL e DPL, com impressão pela rede",
    ),
    (
        "HTTP",
        "Cliente de API: coleções, ambientes, autenticação e a resposta formatada",
    ),
    (
        "Banco de dados",
        "Diagrama do banco (PostgreSQL, MySQL, SQL Server, SQLite) ou desenhado do zero, com DDL e dicionário",
    ),
    (
        "Fluxos",
        "Diagrama de banco por fluxo: ações, passos, o que cada uma insere/altera/consulta, propostas e MCP",
    ),
    (
        "Testes de API",
        "Suítes em YAML com asserções, ambientes e relatórios; também no terminal (aura_fetch testar)",
    ),
];

/// (id, nome, categoria, descrição, ícone, atalho)
pub const FERRAMENTAS: [(&str, &str, &str, &str, &str, &str); 22] = [
    (
        "0",
        "Diagram",
        "Projeto",
        "Mapa da arquitetura de uma pasta",
        "account_tree",
        "Ctrl+1",
    ),
    (
        "1",
        "Ingest",
        "Projeto",
        "Texto único do projeto para um LLM",
        "description",
        "Ctrl+2",
    ),
    (
        "2",
        "RTSP",
        "Câmeras",
        "Câmeras IP, PTZ e zoom",
        "videocam",
        "Ctrl+3",
    ),
    (
        "3",
        "Rede",
        "Rede",
        "Ping, porta TCP, DNS e IP público",
        "lan",
        "Ctrl+4",
    ),
    (
        "4.0",
        "Codificar",
        "Texto e dados",
        "Base64, Base64URL, URL e hex",
        "text_fields",
        "Ctrl+5",
    ),
    (
        "4.1",
        "Hash",
        "Texto e dados",
        "MD5, SHA-1, SHA-256, SHA-512",
        "tag",
        "",
    ),
    (
        "4.2",
        "JSON ↔ YAML",
        "Texto e dados",
        "Converter e formatar",
        "data_object",
        "",
    ),
    (
        "4.3",
        "Diff",
        "Texto e dados",
        "Comparar dois textos",
        "difference",
        "",
    ),
    (
        "4.4",
        "Regex",
        "Texto e dados",
        "Testar expressões regulares",
        "regular_expression",
        "",
    ),
    (
        "5.0",
        "UUID",
        "Geradores",
        "Gerar UUID v4 e v7",
        "fingerprint",
        "Ctrl+6",
    ),
    ("5.1", "Senha", "Geradores", "Senhas fortes", "key", ""),
    (
        "5.2",
        "QR Code e códigos",
        "Geradores",
        "QR, EAN, Code 128 e outros",
        "qr_code",
        "",
    ),
    (
        "6.0",
        "CPF / CNPJ",
        "Validação",
        "Validar e gerar documentos",
        "badge",
        "Ctrl+7",
    ),
    (
        "6.1",
        "JWT",
        "Validação",
        "Abrir, conferir e assinar tokens",
        "token",
        "",
    ),
    (
        "6.2",
        "Cron",
        "Validação",
        "Descrever e ver as próximas execuções",
        "schedule",
        "",
    ),
    (
        "7.0",
        "ZPL / DPL",
        "Etiquetas",
        "Editor e prévia de etiquetas",
        "print",
        "Ctrl+8",
    ),
    (
        "8",
        "HTTP",
        "API",
        "Coleções de requisições, ambientes e respostas",
        "api",
        "Ctrl+9",
    ),
    (
        "9",
        "Banco de dados",
        "Projeto",
        "Diagrama de tabelas, FKs, DDL e dicionário de dados",
        "schema",
        "Ctrl+0",
    ),
    (
        "10",
        "Fluxos",
        "Projeto",
        "Fluxos e ações sobre as tabelas, passo a passo, propostas e MCP",
        "route",
        "",
    ),
    (
        "11",
        "Testes de API",
        "API",
        "Suítes de testes: asserções, ambientes, snapshots, relatórios HTML e JUnit",
        "fact_check",
        "Ctrl+T",
    ),
    (
        "tema",
        "Alternar tema claro/escuro",
        "App",
        "Troca o tema de todo o app",
        "contrast",
        "Ctrl+Shift+L",
    ),
    (
        "atalhos",
        "Atalhos do teclado",
        "App",
        "Lista os atalhos de todas as telas",
        "key",
        "F1",
    ),
];

// A lista em JSON para o `items` da paleta
pub fn comandos() -> String {
    let lista: Vec<serde_json::Value> = FERRAMENTAS
        .iter()
        .map(|(id, nome, categoria, descricao, icone, atalho)| {
            serde_json::json!({
                "id": id, "name": nome, "category": categoria, "description": descricao,
                "icon": format!("material:{icone}"), "shortcut": atalho,
            })
        })
        .collect();
    serde_json::Value::Array(lista).to_string()
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn ids_validos() {
        for (id, ..) in FERRAMENTAS
            .iter()
            .filter(|(id, ..)| !matches!(*id, "tema" | "atalhos"))
        {
            assert!(id.split('.').all(|p| p.parse::<i64>().is_ok()), "{id}");
        }
        assert!(comandos().starts_with('['));
    }
}
// #endregion
