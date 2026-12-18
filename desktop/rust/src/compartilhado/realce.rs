//! Gramáticas de realce que o Aylis não traz (o YAML, saída do JSON ↔ YAML) e o realce que se
//! desliga sozinho com linhas enormes.

use aylis::prelude::*;

// #region Gramáticas
/// YAML mínimo em TextMate: comentários, chaves, strings, números, booleanos/nulo, âncoras e
/// os traços de lista.
const YAML: &str = r##"{
  "scopeName": "source.yaml",
  "patterns": [
    { "match": "#.*$", "name": "comment.line.number-sign.yaml" },
    { "match": "^(\\s*)(-)(?=\\s|$)", "captures": { "2": { "name": "keyword.operator.list.yaml" } } },
    { "match": "([A-Za-z0-9_.\\-\"' ]+?)(:)(?=\\s|$)", "captures": { "1": { "name": "entity.name.tag.yaml" }, "2": { "name": "punctuation.separator.yaml" } } },
    { "begin": "\"", "end": "\"", "name": "string.quoted.double.yaml", "patterns": [{ "match": "\\\\.", "name": "constant.character.escape.yaml" }] },
    { "begin": "'", "end": "'", "name": "string.quoted.single.yaml" },
    { "match": "(?<=[:\\-]\\s)(true|false|yes|no|null|~)(?=\\s*$)", "name": "constant.language.yaml" },
    { "match": "(?<=[:\\-]\\s)[-+]?(\\d+\\.?\\d*([eE][-+]?\\d+)?|0x[0-9a-fA-F]+)(?=\\s*$)", "name": "constant.numeric.yaml" },
    { "match": "[&*][A-Za-z0-9_\\-]+", "name": "variable.other.anchor.yaml" },
    { "match": "(?<=[:\\-]\\s)[^#\\s].*$", "name": "string.unquoted.yaml" }
  ]
}"##;

// Registra as gramáticas no início do app (erro: a linguagem fica sem cor, o app segue)
pub fn registrar() {
    if let Err(erro) = aylis::prelude::textmate::register_grammar("yaml", YAML) {
        eprintln!("aurafetch: gramática YAML recusada: {erro}");
    }
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn yaml_registra() {
        aylis::prelude::textmate::register_grammar("yaml", YAML).expect("gramática YAML");
    }
}
// #endregion

// #region Realce seguro
/// Acima disto numa linha, o CodeEditor fica sem realce: no Aylis 0.26, um único token colorido
/// de 2 MB (uma string longa) custava ~300 MB que não voltavam ao limpar.
pub const LINHA_MAXIMA: usize = 10_000;

// Liga o realce `sintaxe` no editor, ou desliga se o texto tem uma linha longa demais
pub fn sintaxe_segura(ui: &mut Ui, editor: ComponentId, sintaxe: &str, texto: &str) {
    let longa = texto.lines().any(|l| l.len() > LINHA_MAXIMA);
    let _ = ui.set_prop(editor, "syntax", if longa { "" } else { sintaxe });
}
// #endregion
