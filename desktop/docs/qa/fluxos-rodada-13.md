# QA Fluxos — rodada 13 (curta)

Teste às cegas pelo MCP de QA (ui_*, qa_fluxos, qa_captura). Evidências em `docs/qa/evidencias-fluxos-r13/`.

**Contagem:** 0 CRÍTICO · 0 ALTO · 0 MÉDIO · 1 BAIXO.

## 1) Reteste do BAIXO da r12 (auditoria do import por banco) — corrigido
Projeto novo "QA13 Fazenda", PostgreSQL 127.0.0.1, banco fazenda, usuário postgres.
- Senha errada: "O banco recusou o usuário ou a senha."
- Porta 55999: "O servidor recusou a conexão nessa porta (ele está no ar? a porta é essa?)."
- Senha certa: "Importadas: 3 tabela(s) nova(s), 0 atualizada(s)." (raca, animal, pesagem; 2 ligações).
- Auditoria (aba MCP, Atualizar), as três linhas na ordem:
  - `ui · importar_banco · QA13 Fazenda · falhou: O banco recusou o usuário ou a senha.`
  - `ui · importar_banco · QA13 Fazenda · falhou: O servidor recusou a conexão nessa porta (…)`
  - `ui · importar_banco · QA13 Fazenda · Importadas: 3 tabela(s) nova(s), 0 atualizada(s).`
- A senha não aparece na auditoria (busca textual: zero ocorrências; a tentativa da porta fechada usou a senha certa e mesmo assim ela não entrou). (03-auditoria.png)
- Projeto QA13 apagado ("Projeto apagado."); some da lista.

## 2) Fluxo "Compra / IATF" — ok
- Lista de fluxos e combo de visões mostram "Compra / IATF" (sem "?"). 7 passos.
- Status ao abrir: "Compra / IATF: Compra completa: ordem de compra, conclusão, entrada PEPS…". Nenhum "A CONFIRMAR" no status, no passo a passo nem no estado do diagrama (busca deu zero). (01-compra-iatf.png)

## 3) Regressão mínima — ok
- Visões: Diagrama completo (188 ligações), Fluxo: Compra / IATF, Tabelas (101 ligações).
- Hover em `animais.raca_id`: ligação 2 em foco, nós animais/racas; `sair` limpa. (02-hover-fk.png)
- Passo a passo: Próximo até "passo 7 de 7: Baixar lançamento"; Limpar deixa Próximo habilitado.

## Bugs

### [BAIXO] A senha continua no campo depois de apagar o projeto
- Onde: aba Importar, depois de "Apagar projeto".
- Passos: 1. Criar projeto, importar do PostgreSQL com a senha. 2. Apagar o projeto. 3. Voltar à aba Importar.
- Esperado: campo de senha vazio (era assim na r12, segundo o relatório dela).
- Obtido: o campo segue preenchido (mascarado, 24 caracteres = o tamanho da senha usada); host, porta, banco e usuário também ficam. Não aparece em claro, mas fica pronta para o próximo projeto aberto. Limpei à mão.
- Evidência: leitura de `edtSenha.text` via ui_get (mascarado).

## Estado final
Real "Manejo Animal" aberto, intacto (41 tabelas, 188 ligações), visão Diagrama completo, QA13 apagado, campo de senha limpo, MCP do app desligado (chkMcp = false).

## Não testado
- Diálogos reais (sem modo QA), MySQL, layout em outras larguras nesta rodada.

## Sugestões de UX
1. Após o import com sucesso, o status volta ao resumo genérico do projeto; o "Importadas: …" só fica na aba Importar. Manter a mensagem no status por alguns segundos ajudaria.
2. Depois de "Apagar projeto", o status fica "Projeto apagado." sem dizer qual projeto ficou aberto.
