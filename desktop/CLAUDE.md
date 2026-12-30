# AuraFetch desktop (Aylis + Rust)

As regras do Aylis para agentes estão em @AGENTS.md. Este arquivo acrescenta as do projeto.

## Contexto
- Reescrita do AuraFetch (app React/Tauri na raiz do repositório) como app desktop do Aylis.
  O app antigo **não** é tocado por aqui; os problemas dele estão no `ANALISE.md` da raiz.
- Feito: Diagram e Ingest (novas), RTSP e o porte de todas as DevTools antigas, já corrigidas.

## Regras de trabalho com a IDE
- Com o projeto aberto na IDE, forms, `.aylisproj` e código só pelo MCP `aylis`
  (`edit_code`, `set_properties`...), nunca gravando direto. `rust/generated/` é só leitura.
- Ao fim de cada etapa: `aylis-tool check AuraFetch.aylisproj`, `build` e o app rodando.

## Organização (por assunto) — skills `padrao-frontend` e `padrao-backend`
- Um assunto por ferramenta, espelhado em forms e código:
  - `forms/<assunto>/<assunto>.json` → `rust/src/forms/<assunto>/...` (tela)
  - `rust/src/modulos/<assunto>/` → lógica sem tela (varrer pasta, montar grafo, contar tokens).
  - `rust/src/compartilhado/` → o que 2+ ferramentas usam (ler pasta respeitando `.gitignore`...).
- Assuntos: `diagram`, `ingest`, `rtsp`, `rede`, `texto`, `geradores`, `validacao`, `etiquetas`.
  O `frmPrincipal` só navega (`NavigationRail` + `FormStack`).
- Categoria com várias ferramentas (texto, geradores, validação, etiquetas): o form da
  categoria `frm<Cat>` tem um `TabControl` `tabFerramentas`; cada `TabItem` traz um `Frame`
  com o form da ferramenta (`forms/<cat>/<ferramenta>.json` → `rust/src/forms/<cat>/<ferramenta>.rs`).
  O nome do form da ferramenta não pode ser igual ao da categoria (`frmEtiquetas` × `frmZplDpl`).
- Ferramenta nova numa categoria nova: form da categoria, entrada no `items`/`icons` do
  `navFerramentas` e no `tab_forms` do `pilhaFerramentas`, na mesma ordem; o form novo
  também entra na lista `forms` do `.aylisproj` (senão o `generate` não o vê).
- `rust/tests/telas.rs` cria cada categoria e confere que cada ferramenta montou: ferramenta
  nova ganha o `assert` dela.

## Convenções
- 4 espaços, `rustfmt`, `// #region X` / `// #endregion` e um comentário curto em português
  acima de cada função/handler.
- Nomes de domínio em português; componentes com prefixo de tipo (`lbl`, `btn`, `edt`, `nav`).
- Sem `unwrap` em caminho de usuário: handlers devolvem erro e o Aylis mostra.
- Trabalho demorado (varrer projeto, conectar câmera) em segundo plano (`ui.background`).
- Segurança (lições do `ANALISE.md`): nada de shell com texto do usuário (use `Command` com
  argumentos separados e validados), leitura de arquivos só dentro da pasta escolhida.

- Rede: tudo que recebe host passa por `compartilhado::rede::ler_host` (recusa `-` no
  começo, espaço e controle). Credenciais em URL vão codificadas e nunca aparecem em tela,
  log ou lista salva (`Endereco::mascarado`). Envio de dado do usuário a serviço de fora
  (Labelary, DoH, ipinfo) só por ação explícita e por HTTPS.

## Porte das ferramentas antigas (feito)
As 20 DevTools antigas viraram 14 ferramentas por assunto, sem as duplicadas:
1. **Rede** — NetworkTool + IpInfo + DNS + Ping.
2. **Texto e dados** — Codificar (Base64 + URL), Hash, JSON↔YAML, Diff, Regex.
3. **Geradores** — UUID, Senha, Códigos (QR + barras).
4. **Validação** — CPF/CNPJ, JWT (as duas antigas em uma), Cron.
5. **Etiquetas** — ZPL / DPL (LabelPrinterTool dividido em `modulos/etiquetas`).
6. **RTSP** — sonda, vídeo, PTZ ONVIF e Yoosee, foto/MJPEG por HTTP, zoom digital, log de descoberta.
Fora das DevTools fica o cliente HTTP (o app principal): é um projeto à parte.

## Onde parou — tela Banco (branch `feat/diagrama-banco`)
- Diagrama de banco (PG e MySQL): leitura do schema só pelo catálogo, import de SQL, edição e exportação de DDL entre dialetos. QA às cegas até a r21, sem CRÍTICO/ALTO/MÉDIO pendente.
- PR #3 aberto para `feat/desktop-aylis`, ainda sem merge (aguarda o Eder).
- Os relatórios de QA ficam fora do git (`docs/qa/`, `desktop/docs/qa/` no .gitignore); copie à mão se quiser levá-los.
- Testes de integração precisam de containers PG/MySQL próprios com senha no chaveiro; os da última rodada foram destruídos — recrie antes de rodar `tests/banco_matriz.rs`.
- Próximos passos: revisar e mergear o PR #3; no Windows, conferir `cargo test` e o build do Aylis.
