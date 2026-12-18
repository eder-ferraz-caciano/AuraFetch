# AuraFetch desktop: visual direction

Target: a professional developer tool, in the line of Raycast, Linear, Warp and DevToys. It must be **at least as good as the old web app** (captures in `docs/design/web/`) and better on density, consistency and keyboard use.

Everything below is built from what Aylis 0.26 offers:
- JSON theme with `base`, `colors`, `fonts`, `radius`, `spacing`, `shadows` and `styles` per class (`Panel.card`);
- project colours (`colors` in the `.aylisproj`) with opacity (`primary/15`);
- `CommandPalette`, `EmptyState`, `ToastStack`, `SkeletonLoader`, `SegmentedControl`, `CodeEditor`, `Badge`, `Chip`, `Icon`;
- Material Symbols icons;
- fonts embedded from `resources/fonts` (Inter, JetBrains Mono).

## 1. What works in the web app (keep)

| Seen in the captures | Why it works |
|---|---|
| Near-black background with a soft violet glow in the corner (`00`, `01`) | Depth without noise; it is the product's identity |
| Single indigo accent `#6366F1` (active button, tabs, sliders) | One colour means "action/selection"; the rest is neutral |
| Tool grid as cards with icon, title and one line of description (`01`) | Scannable at a glance; the icon carries the category |
| Uniform tool header: ← back + title (`02`–`11`) | Predictable; the user always knows where they are |
| Section labels in small caps (`TEXTOS (UM POR LINHA)`, `ORIGINAL`) | Clear hierarchy without big headings |
| Monospace inside fields for code/data (`09` ZPL, `10` RTSP URL) | Data reads like data |
| Empty state with an icon, title and one hint line (`02`–`11`) | No tool opens "blank" |
| Mode pills (`CODIFICAR/DECODIFICAR`, `v1 v4 v7`, `ZPL/DPL`) | Choosing a mode is one click, and the state shows |
| Warning bar in amber (`08`, `10`) | Context without blocking |

**What fails in the web app (to beat):**
- low contrast on secondary text (`#64748B` on `#12131C`);
- too much empty space below the fields;
- no search and no shortcuts;
- an empty left column in Dev Tools;
- no visible copy feedback;
- grid and tool don't coexist (you lose context when you enter).

## 2. Structure

```
┌────────────┬─────────────────────────────────────────────────────────┐
│ ◆ AuraFetch│  [icon] Tool title                     [actions] [⋯]    │ ← ToolHeader 56 px
│ ⌕ Ctrl+K   │  one-line description                                   │
│────────────│─────────────────────────────────────────────────────────│
│ ◇ Diagram  │  ┌ toolbar: modes (Segmented) · options · primary ┐     │ ← 44 px
│ ◇ Ingest   │  └───────────────────────────────────────────────┘     │
│ ◇ RTSP     │  ┌ INPUT ────────────┐  ┌ OUTPUT ───────────[⧉]┐      │ ← cards, 16 px gap
│ NETWORK    │  │ mono              │  │ mono                 │      │
│ ◇ Rede     │  └───────────────────┘  └──────────────────────┘      │
│ TEXT       │                                                         │
│ ◇ Codificar│                                    status · Ctrl+Enter │ ← StatusBar 28 px
│ ...        │                                                         │
└────────────┴─────────────────────────────────────────────────────────┘
  240 px (64 px collapsed)
```

### Sidebar
It replaces the current `NavigationRail` + category tabs.
- **List all 16 tools flat**, grouped by category titles in small caps: Análise, Câmera, Rede, Texto e dados, Geradores, Validação, Etiquetas.
- **Each item:** a 20 px icon, the name, a 32 px row and radius `md`.
  - The selected item gets a `primary/14` fill with `primary` text.
  - Hover gets `text/6`.
- **Top:** logo and the search field "Buscar ferramenta  Ctrl+K", which opens the `CommandPalette`.
- **Bottom:**
  - light/dark theme toggle;
  - Atalhos (`?`);
  - version.
- **Collapsible to 64 px** (icons only, with a tooltip) via `Ctrl+B`.

**Consequence:** each tool is a direct entry in the `FormStack`, and the category `TabControl`s go away.

### Tool header (one global component, `frmCabecalho` reused)
- A 24 px icon on a 36 px tile with fill `primary/14` and radius `lg`.
- Title in `title` (18/600) and description in `text_muted` (13).
- Actions on the right, at most 3 visible; the rest go in a `⋯` menu (Limpar, Exemplo, Copiar tudo).

### Status bar (bottom of each tool)
- Left: the result in one line ("3 de 4 válidos", "12 ms", "152 arquivos · 450 k tokens").
- Right: the hint for the main shortcut.
- It replaces the loose "Situação" labels of today's tools.

## 3. Tokens

The theme lives in `themes/aurafetch.json` (dark, `base: "Aylis Dark"`) and `themes/aurafetch-light.json`, both in `family: "AuraFetch"`. The project uses `"theme": "AuraFetch"` to follow the system theme, with a manual toggle.

### Colours
| Token | Dark | Light | Use |
|---|---|---|---|
| `background` | `#0B0B10` | `#F7F7FA` | window |
| `sidebar` (project) | `#0F1016` | `#EFEFF4` | side column |
| `surface` | `#15161F` | `#FFFFFF` | cards, fields |
| `surface_2` | `#1C1D29` | `#F1F2F6` | toolbar, field header, hover |
| `border` | `white/8` | `black/9` | 1 px dividers |
| `border_strong` (project) | `white/14` | `black/16` | fields, focus off |
| `text` | `#EDEEF3` | `#14151C` | main |
| `text_muted` | `#9A9DB0` | `#5B5F72` | secondary (**AA 4.5:1** on `surface`; the web app failed here) |
| `text_faint` (project) | `#6B6F84` | `#8A8EA0` | placeholder, small-caps labels |
| `primary` | `#7C7FF5` | `#5457E6` | the single accent (the web app's indigo, adjusted for contrast) |
| `primary_hover` | `#9497F8` | `#4346D6` | |
| `primary_soft` | `primary/14` | `primary/10` | selection, pills |
| `accent` | `#B07CF7` | `#8B4FE0` | violet of the glow and the logo gradient only |
| `success` / `_soft` | `#34D399` / `/14` | `#059669` / `/10` | ✔, valid |
| `warning` / `_soft` | `#FBBF24` / `/14` | `#B45309` / `/10` | notices (the amber bar) |
| `danger` / `_soft` | `#F87171` / `/14` | `#DC2626` / `/10` | ✖, errors |
| `info` / `_soft` | `#60A5FA` / `/14` | `#2563EB` / `/10` | |
| `selection` | `primary/35` | `primary/22` | selected text |
| `focus_ring` | `primary/60` | `primary/50` | 2 px focus ring |

**Rule:** colour carries meaning. Only `primary` signals action and selection, and only success/warning/danger/info signal state. No decorative colours outside the glow.

### Typography
Embedded in `assets/fonts/`: **Inter** (UI, already embedded) and **JetBrains Mono** (code and data). Replace every `monospace`.

| Token (`fonts`) | Font | Size/weight | Use |
|---|---|---|---|
| `default` | Inter | 13 / 400 | body, fields |
| `small` | Inter | 12 / 400 | descriptions, status |
| `caption` | Inter | 11 / 600, `letter_spacing` 0.6, uppercase | section labels (`ORIGINAL`, `SAÍDA`) |
| `title` | Inter | 18 / 600 | tool header |
| `heading` | Inter | 15 / 600 | card title, empty state |
| `mono` | JetBrains Mono | 12.5 / 400 | Memo/CodeEditor, URLs, hashes, tokens, IPs |

### Spacing and radii
- **4 px grid** (`spacing`): `xs 4`, `sm 8`, `md 12`, `lg 16`, `xl 24`, `2xl 32`.
- Content padding is `xl`. The gap between cards is `lg`, and the gap inside a toolbar is `sm`.
- **Radii** (`radius`): `sm 6` (button, field, pill), `md 8` (sidebar item, chip), `lg 12` (card), `xl 16` (dialogs, palette).
- **Heights:** control 32 px (compact) / 36 px (primary), sidebar row 32 px, toolbar 44 px.
- **Shadows:** almost none in dark mode; separation comes from `border` and `surface`. `md` only on the palette, toasts and menus.

### Styles per class (`styles` in the theme)
| Style | Definition |
|---|---|
| `Panel.card` | fill `surface`, 1 px `border`, radius `lg`, padding `lg` |
| `Panel.toolbar` | fill `surface_2`, radius `md`, padding `sm md` |
| `Panel.sidebar` | fill `sidebar`, right border `border` |
| `Label.caption` | font `caption`, text `text_faint` |
| `Label.status` | font `small`, text `text_muted` |
| `Memo.code`, `Edit.code` | font `mono`, fill `background` (dark) for an "inset" look, border `border_strong`, focus `primary` |
| `Button` (primary) | fill `primary`, text `on_primary`, radius `sm`, height 32; hover `primary_hover`; 120 ms transition |
| `Button.secondary` | fill `surface_2`, 1 px border `border_strong` |
| `Button.ghost` | no fill; hover `text/6` (actions in the header and copy) |
| `Button.icon` | 32×32, `ghost`, 18 px icon |
| `SegmentedControl` | `surface_2` track, selected pill `primary_soft` + text `primary`, sliding (already native) |

## 4. Shared components (`rust/src/compartilhado/ui/` + forms in `forms/comum/`)

1. **CabecalhoFerramenta:** icon, title, description, actions.
2. **CampoCodigo:** a `CodeEditor` with a header showing the label (caption), a counter (lines/characters) and actions (⧉ copy, ⤓ save, ✕ clear).
   - It replaces every input/output Memo.
   - It brings line numbers, syntax highlighting (JSON, YAML, ZPL as text) and mono.
3. **Copy feedback:**
   - The ⧉ button turns ✓ in `success` for 1.2 s.
   - A `ToastStack` at the bottom right shows "Copiado" (or "Copiado: 3 linhas"), for 2 s.
   - One copy function in `compartilhado` that every tool calls.
4. **States:**
   - **Empty:** an `EmptyState` with the tool's icon, a title and a hint.
     - The action is "Inserir exemplo", in every tool that has an example: JWT, Cron, Regex, Diff, JSON, Etiquetas, Códigos.
   - **Loading:** a `SkeletonLoader` in the output area (Diagram, Ingest, Rede, RTSP), the busy button showing a `ProgressCircle` of 14 px plus "Testando…", and the button disabled.
   - **Error:** a `Banner` in `danger_soft` above the output with an icon, the message and a "Detalhes" link. Handler errors stop opening a modal dialog; modals are reserved for destructive confirmation.
   - **Warning:** a `Banner` in `warning_soft` (for example "a prévia exata envia o ZPL ao Labelary").
5. **Badge/Chip:** for status (✔ válido, vencido, ONVIF 8080, 200 OK), in the `_soft` colours with the text in the solid colour.
6. **CommandPalette:**
   - one entry per tool (category, description, icon, shortcut);
   - the tools' commands (Inserir exemplo, Copiar saída, Limpar);
   - "Alternar tema";
   - 8 recent items.

## 5. Shortcuts (Form `key_preview` on `frmPrincipal`)
| Shortcut | Action |
|---|---|
| `Ctrl+K` | command palette (search tools and actions) |
| `Ctrl+1…9` | the first 9 tools in the sidebar |
| `Ctrl+B` | collapse/expand the sidebar |
| `Ctrl+Enter` | the tool's primary action (Gerar, Testar, Analisar, Imprimir) |
| `Ctrl+Shift+C` | copy the main output |
| `Ctrl+L` | clear the tool |
| `Ctrl+E` | insert an example |
| `Ctrl+Shift+L` | switch light/dark theme |
| `?` / `F1` | shortcuts sheet |

The hint for the primary action's shortcut appears in the status bar and in the button tooltip.

## 6. Motion (short and functional; durations in `durations`)
- Hover and press: 120 ms.
- Tool change: the content fades and slides 8 px in 160 ms (`FormStack` transition).
- `SegmentedControl` slides; toasts slide in from the right.
- Skeleton with a shimmer.
- No decorative animation. Respect "reduce motion" (durations at 0).

## 7. Icons (Material Symbols Rounded, `-fill` variant for the selected item)
| Tool | Icon |
|---|---|
| Diagram | `account_tree` |
| Ingest | `description` |
| RTSP | `videocam` |
| Rede | `lan` |
| Codificar | `swap_horiz` |
| Hash | `tag` |
| JSON↔YAML | `data_object` |
| Diff | `difference` |
| Regex | `regex` |
| UUID | `fingerprint` |
| Senha | `password` |
| Códigos | `qr_code_2` |
| CPF/CNPJ | `badge` |
| JWT | `key` |
| Cron | `schedule` |
| Etiquetas | `print` |

## 8. Per-tool layout (summary)
- **Text tools** (Codificar, Hash, JSON↔YAML, Regex, JWT, CPF/CNPJ): two `CampoCodigo`s side by side, input and output, 50/50 with a `Splitter`. They switch to stacked below 900 px. Mode goes in a `SegmentedControl` in the toolbar.
- **Generators** (UUID, Senha, Códigos):
  - options in the toolbar;
  - results as a list of rows in mono with ⧉ per row;
  - "Copiar todos" in the header.
  - Códigos shows previews in a grid of cards.
- **Diagram / Ingest:** a toolbar with folder + Analisar; the result takes the whole area; metrics as `KpiCard`s (files, dependencies, tokens).
- **RTSP:**
  - the video as a hero (16:9, radius `lg`, black background);
  - a 320 px side column with cards: Diagnóstico, PTZ (a circular d-pad), HTTP;
  - a "● ao vivo" badge.
- **Rede:** a `SegmentedControl` Ping · Porta · DNS · IP; the result as a table/list with times as badges.
- **Etiquetas:** three columns (code | elements | preview); the preview card shows the label as "paper" (white with a shadow) on a neutral background.

## 9. Acceptance criteria (each step)
- Dark and light are both legible: AA contrast on text, and every interactive state (hover, press, focus, disabled) is visible.
- **No tool:**
  - opens blank (empty state);
  - has a loose `Label` for status (status bar);
  - shows code without mono;
  - copies without feedback.
- Ctrl+K finds every tool by name, with or without accents.
- **Screenshot per step:** use `aylis::headless::Headless` in a test (`tests/fotos.rs`, `#[ignore]`), which writes `docs/design/desktop/<etapa>-<ferramenta>-{escuro,claro}.png`. It is reproducible, needs no window and doesn't depend on the IDE.

## 10. Plan (after the QA test is released, one commit per step)
1. Theme (`themes/aurafetch*.json`), project colours, embedded JetBrains Mono, theme toggle.
2. Global components: sidebar + palette + shortcuts, header, `CampoCodigo`, toast/copy, states. Remove the category `TabControl`s.
3. Text tools.
4. Generators.
5. Validation.
6. Rede.
7. Diagram and Ingest.
8. RTSP.
9. Etiquetas.
10. Final review in both themes, plus before/after captures.
