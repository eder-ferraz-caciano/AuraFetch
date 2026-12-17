# AuraFetch — guia para agentes de IA

Aplicativo feito com o Aylis: a tela (forms, temas, imagens) é descrita em
JSON e o código dos eventos fica em Rust, na pasta `rust/`. Este arquivo foi criado
pelo "Novo projeto" da IDE do Aylis; pode editar à vontade (a IDE não o refaz).

## Onde está cada coisa

| Caminho | O que é |
|---|---|
| `AuraFetch.aylisproj` | O projeto: forms, tema, idioma, alvos e publicação |
| `forms/*.json` | Os forms (a tela), no formato do Aylis (`{"aylis": 1, "root": {...}}`) |
| `themes/`, `assets/`, `locales/` | O tema, as imagens, fontes e sons, e as traduções |
| `rust/generated/` | Gerado pela IDE a cada "Gerar código": **somente leitura** |
| `rust/` (o resto) | O código do app: **é seu** |

## O código em Rust

- Gerados (não edite): `rust/generated/` inteiro (as structs dos forms, o acesso tipado e o
  registro dos handlers). A IDE também acerta as features e os caminhos do `Cargo.toml` e põe
  os `mod` que faltam no `src/lib.rs`; o resto desses arquivos é seu.
- Seus: `rust/src/lib.rs` (o `app()`), `rust/src/main.rs`, `rust/src/forms/<form>.rs` (os
  eventos de cada form), os seus módulos e `rust/tests/`.
- Um handler novo entra no fim do `impl` do form:

  ```rust
  pub fn btnSalvar_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
      let nome = self.edtNome.text(ui);
      self.lblResposta.set_text(ui, format!("Olá, {nome}!"));
  }
  ```

  Num evento-pergunta (`before_post`, `on_close_query`...) o handler devolve
  `Result<(), String>`: `Err(mensagem)` recusa (o `?` repassa).
- Outro form pelo tipo: `let form = FrmClientes::create(ui)?; ui.show(form)?;`.
- Chegar a um form aberto: `FrmClientes::get(ui)` (e `get_mut`) é para outro form, um timer
  ou a bandeja. Dentro de um handler do próprio form ele dá `None` (a instância está emprestada
  ao handler): ali, use o `self`; numa função que o handler chama, receba o `self` ou use
  `FrmClientes::components(ui)` (os componentes, sem o estado).
- Mensagem: `message_dlg(ui, "Gravado.", DlgKind::Information, &[ModalResult::Ok], |_, _| {});`.
- Segundo plano: `ui.background(owner, move || trabalho(), move |ui, resultado| { ... })` roda o
  trabalho noutra thread e o fim na tela, só se o form `owner` ainda existir (no navegador, o
  trabalho roda na thread da tela). Com uma thread sua, volte à tela com
  `let poster = ui.poster();` e `poster.post(move |ui| ...)` (ou `post_to(owner, ...)`).
- Testes: `cargo test` na pasta `rust/` (`rust/tests/*.rs`): `let mut app = <crate>::app()?;`
  monta o app sem janela, e `app.ui.fire(id, "on_click", &EventArgs::None)` dispara um evento.

## Regras do código

- **Gerado × seu.** O que a IDE gera fica em `generated/` (e nos arquivos marcados como gerados
  acima) e é refeito a cada geração: não edite. O arquivo de cada form é seu; a IDE só acrescenta
  no fim dele os handlers novos que você ligar a um evento.
- **Acesso tipado.** Use os componentes pelo nome tipado gerado (exemplos acima), nunca
  procurando pelo nome em texto: renomear um componente vira erro de compilação, e não um erro
  em tempo de execução.
- **Nada de banco na tela.** Sem conexão, SQL ou driver no código da tela: o `ClientDataSet`
  guarda os dados e as alterações (o delta), e quem aplica no banco é o backend.
- **Mensagens ao usuário** pelo diálogo do Aylis (o `MessageDialog`/`message_dlg`), nunca a
  caixa de mensagem do sistema: ela sai igual em todas as plataformas e com o tema do app.
- **Eventos um por vez.** Os handlers rodam na thread da tela, um de cada vez. Trabalho demorado
  vai para outra thread, e o resultado volta à tela pelo `post`/`post_to` (veja acima); no
  navegador não há threads.
- **Erro num handler** recusa a ação (um evento-pergunta, como `before_post`, mostra a mensagem
  e não deixa gravar) e aparece na caixa de erro do Aylis: o app não cai.

## Forms e a IDE

Com o projeto aberto na IDE do Aylis, **não grave os arquivos do projeto direto** (forms, temas,
`.aylisproj`, código): a IDE guarda o que está aberto na memória e perderia a mudança ao salvar.
O `.mcp.json` desta pasta liga o agente à IDE (`aylis-tool mcp`), e as instruções do servidor
dizem as ferramentas para mudar os forms e o código, compilar, testar e comandar o app.
Sem a IDE: `aylis-tool run AuraFetch.aylisproj` executa.
