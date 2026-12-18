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
- Assuntos: `diagram`, `ingest`, `rtsp`, `rede`. O `frmPrincipal` só navega (`NavigationRail` + `FormStack`).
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

## Porte das ferramentas antigas (etapa 5, por lotes)
As ~20 DevTools antigas viram poucas ferramentas por assunto (sem as duplicadas):
1. **Rede** ✔ — NetworkTool + IpInfo + DNS + Ping (ping por plataforma, host validado).
2. **Texto e dados** — Base64, URL encode, Hash, JSON↔YAML, Diff, Regex.
3. **Geradores** — UUID, Senha, QR Code, Código de barras.
4. **Validação** — CPF/CNPJ, JWT (as duas antigas em uma), Cron.
5. **Etiquetas** — LabelPrinterTool (1.230 linhas, dividir em módulos).
Fora das DevTools fica o cliente HTTP (o app principal): é um projeto à parte.
