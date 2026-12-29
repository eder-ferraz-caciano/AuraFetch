# Bug (rascunho): IDE do Aylis trava em toda chamada MCP depois do open_project

## Ambiente
- aylis-tool / aylis-ide 0.26.0 (`~/.local/share/aylis-ide/bin`)
- Fedora, kernel 7.3.10-300.fc45.x86_64, sessão Wayland (`wayland-0`)
- Cliente: Claude Code pelo `aylis-tool mcp` (`.mcp.json` do projeto)
- Projeto: `AuraFetch.aylisproj` (Rust), 2026-12-29

## Passos
1. Sem nenhuma IDE aberta, iniciar em segundo plano: `aylis-ide <caminho>/AuraFetch.aylisproj`.
2. MCP `open_project` com o mesmo caminho: responde na hora (`"Projeto AuraFetch aberto (Rust)"`).
3. MCP `open_form` com um form pequeno (`frmEtiquetas`, 675 bytes) ou com o `frmHttp` (54 KB).

## Esperado
O form abre no designer e a chamada responde.

## Obtido
- `open_form` volta `in_progress` depois de 45 s e nunca termina (acompanhado até 144 s).
- `list_components` e `dialog_state` ficam no mesmo estado. O Eder conferiu a janela e não havia diálogo modal.
- O tamanho do form não importa: travam o pequeno e o grande.
- Na primeira tentativa (pid 1546956), a IDE saiu sozinha minutos depois, sem nada no stdout/stderr.
- A IDE anterior (pid 3814037) tinha o mesmo sintoma: `status` e `open_project` ficaram em in_progress por mais de 30 min.

## Dados coletados (pid 1556241, travado)
- `stat`: estado S, utime 52 e stime 33, sem variação em 3 s (CPU parada, sem laço ocupado).
- 25 threads, RSS ~234 MB. `wchan` por thread:
  - `aylis-ide` (principal e mais uma): `poll_schedule_timeout` ×2 e `futex_do_wait` ×2.
  - `aylis-ide-mcp`: `inet_csk_accept`. `aylis-ide-mcp-t`: `futex_do_wait`.
  - `aylis-controle`: `inet_csk_accept`.
  - `aylis-ide:gl0`, `zcq0`, `zfq0`, `zcfq0..3`, `gdrv0`, `disk$0..3`, `blocking-1`: `futex_do_wait`.
  - `async-io`: `ep_poll`. `gilrs`: `poll` / `nanosleep`.
- Com `RUST_LOG=debug` não saiu nenhuma linha no stdout/stderr.
- Não há arquivos de log em `~/.local/share/aylis-ide` nem em `~/.cache/aylis`. Só existe `~/.config/aylis-ide/config.json`.

## Hipótese
A thread do MCP (`aylis-ide-mcp-t`) espera em futex a resposta da thread da tela, e a tela está parada em `poll` sem processar a fila. Possível causa: a janela, aberta em segundo plano no Wayland, não recebe frame/redraw e o laço de eventos não drena os pedidos do MCP. O `open_project` responde porque não precisa da tela; `open_form`, `list_components` e `dialog_state` precisam dela e travam.

## Contorno usado
Com todas as IDEs fechadas, os forms foram editados direto no JSON, seguindo o formato dos existentes. Depois: `aylis-tool generate`, `aylis-tool check`, `cargo build` / `cargo test`.
