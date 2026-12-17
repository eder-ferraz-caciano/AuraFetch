# AuraFetch desktop (Aylis + Rust)

As regras do Aylis para agentes estão em @AGENTS.md. Este arquivo acrescenta as do projeto.

## Contexto
- Reescrita do AuraFetch (app React/Tauri na raiz do repositório) como app desktop do Aylis.
  O app antigo **não** é tocado por aqui; os problemas dele estão no `ANALISE.md` da raiz.
- Ordem: Diagram e Ingest (novas) → RTSP → portar as antigas aos poucos, já corrigidas.

## Regras de trabalho com a IDE
- Com o projeto aberto na IDE, forms, `.aylisproj` e código só pelo MCP `aylis`
  (`edit_code`, `set_properties`...), nunca gravando direto. `rust/generated/` é só leitura.
- Ao fim de cada etapa: `aylis-tool check AuraFetch.aylisproj`, `build` e o app rodando.

## Organização (por assunto) — skills `padrao-frontend` e `padrao-backend`
- Um assunto por ferramenta, espelhado em forms e código:
  - `forms/<assunto>/<assunto>.json` → `rust/src/forms/<assunto>/...` (tela)
  - `rust/src/modulos/<assunto>/` → lógica sem tela (varrer pasta, montar grafo, contar tokens).
  - `rust/src/compartilhado/` → o que 2+ ferramentas usam (ler pasta respeitando `.gitignore`...).
- Assuntos: `diagram`, `ingest`, `rtsp`. O `frmPrincipal` só navega (`NavigationRail` + `FormStack`).
- Ferramenta nova = form novo em `forms/<assunto>/`, entrada no `items`/`icons` do
  `navFerramentas` e no `tab_forms` do `pilhaFerramentas`, na mesma ordem.

## Convenções
- 4 espaços, `rustfmt`, `// #region X` / `// #endregion` e um comentário curto em português
  acima de cada função/handler.
- Nomes de domínio em português; componentes com prefixo de tipo (`lbl`, `btn`, `edt`, `nav`).
- Sem `unwrap` em caminho de usuário: handlers devolvem erro e o Aylis mostra.
- Trabalho demorado (varrer projeto, conectar câmera) em segundo plano (`ui.background`).
- Segurança (lições do `ANALISE.md`): nada de shell com texto do usuário (use `Command` com
  argumentos separados e validados), leitura de arquivos só dentro da pasta escolhida.
