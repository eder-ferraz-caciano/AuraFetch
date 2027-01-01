
/// Um CodeEditor de um form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CodeEditor {
    pub id: ComponentId,
}

impl Handle for CodeEditor {
    fn id(&self) -> ComponentId {
        self.id
    }
}

/// Quem disparou um handler tipado (`sender: CodeEditor`): só um CodeEditor.
impl aylis::prelude::FromSender for CodeEditor {
    fn from_sender(ui: &Ui, id: ComponentId) -> Option<Self> {
        (ui.class_name(id) == Some("CodeEditor")).then_some(Self { id })
    }
}

impl CodeEditor {
    pub fn highlight_line_budget_ms(self, ui: &Ui) -> f64 {
        handles::read(ui, self.id, "highlight_line_budget_ms").and_then(|v| v.to_f64().ok()).unwrap_or_default()
    }
    pub fn set_highlight_line_budget_ms(self, ui: &mut Ui, value: f64) {
        handles::write(ui, self.id, "highlight_line_budget_ms", value)
    }
    pub fn on_word_click(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_word_click"))
    }
    pub fn set_on_word_click(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_word_click", Into::<String>::into(value))
    }
    pub fn on_complete_request(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_complete_request"))
    }
    pub fn set_on_complete_request(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_complete_request", Into::<String>::into(value))
    }
    pub fn on_signature_request(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_signature_request"))
    }
    pub fn set_on_signature_request(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_signature_request", Into::<String>::into(value))
    }
    pub fn on_hover_index(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_hover_index"))
    }
    pub fn set_on_hover_index(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_hover_index", Into::<String>::into(value))
    }
    pub fn minimap(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "minimap").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_minimap(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "minimap", value)
    }
    pub fn folding(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "folding").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_folding(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "folding", value)
    }
    pub fn color_theme(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "color_theme"))
    }
    pub fn set_color_theme(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "color_theme", Into::<String>::into(value))
    }
    pub fn overscroll(self, ui: &Ui) -> aylis::prelude::Overscroll {
        handles::read_enum::<aylis::prelude::Overscroll>(ui, self.id, "overscroll")
    }
    pub fn set_overscroll(self, ui: &mut Ui, value: aylis::prelude::Overscroll) {
        handles::write(ui, self.id, "overscroll", PropValue::enum_value(value))
    }
    pub fn text(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "text"))
    }
    pub fn set_text(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "text", Into::<String>::into(value))
    }
    pub fn placeholder(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "placeholder"))
    }
    pub fn set_placeholder(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "placeholder", Into::<String>::into(value))
    }
    pub fn border(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "border").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_border(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "border", value)
    }
    pub fn plain(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "plain").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_plain(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "plain", value)
    }
    pub fn read_only(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "read_only").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_read_only(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "read_only", value)
    }
    pub fn sensitive(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "sensitive").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_sensitive(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "sensitive", value)
    }
    pub fn max_length(self, ui: &Ui) -> i64 {
        handles::read(ui, self.id, "max_length").and_then(|v| v.to_i64().ok()).unwrap_or_default()
    }
    pub fn set_max_length(self, ui: &mut Ui, value: i64) {
        handles::write(ui, self.id, "max_length", value)
    }
    pub fn allowed_chars(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "allowed_chars"))
    }
    pub fn set_allowed_chars(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "allowed_chars", Into::<String>::into(value))
    }
    pub fn blocked_chars(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "blocked_chars"))
    }
    pub fn set_blocked_chars(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "blocked_chars", Into::<String>::into(value))
    }
    pub fn only_allowed(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "only_allowed").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_only_allowed(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "only_allowed", value)
    }
    pub fn char_map(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "char_map"))
    }
    pub fn set_char_map(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "char_map", Into::<String>::into(value))
    }
    pub fn char_case(self, ui: &Ui) -> aylis::prelude::CharCase {
        handles::read_enum::<aylis::prelude::CharCase>(ui, self.id, "char_case")
    }
    pub fn set_char_case(self, ui: &mut Ui, value: aylis::prelude::CharCase) {
        handles::write(ui, self.id, "char_case", PropValue::enum_value(value))
    }
    pub fn h_align(self, ui: &Ui) -> aylis::prelude::TextAlign {
        handles::read_enum::<aylis::prelude::TextAlign>(ui, self.id, "h_align")
    }
    pub fn set_h_align(self, ui: &mut Ui, value: aylis::prelude::TextAlign) {
        handles::write(ui, self.id, "h_align", PropValue::enum_value(value))
    }
    pub fn wrap(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "wrap").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_wrap(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "wrap", value)
    }
    pub fn scroll_gutter(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "scroll_gutter").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_scroll_gutter(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "scroll_gutter", value)
    }
    pub fn trimming(self, ui: &Ui) -> aylis::prelude::Trimming {
        handles::read_enum::<aylis::prelude::Trimming>(ui, self.id, "trimming")
    }
    pub fn set_trimming(self, ui: &mut Ui, value: aylis::prelude::Trimming) {
        handles::write(ui, self.id, "trimming", PropValue::enum_value(value))
    }
    pub fn syntax(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "syntax"))
    }
    pub fn set_syntax(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "syntax", Into::<String>::into(value))
    }
    pub fn keyword_color(self, ui: &Ui) -> aylis::prelude::Color {
        handles::read(ui, self.id, "keyword_color").and_then(|v| v.to_color().ok()).unwrap_or_default()
    }
    pub fn set_keyword_color(self, ui: &mut Ui, value: impl Into<handles::ColorRef>) {
        handles::write(ui, self.id, "keyword_color", Into::<handles::ColorRef>::into(value))
    }
    pub fn type_color(self, ui: &Ui) -> aylis::prelude::Color {
        handles::read(ui, self.id, "type_color").and_then(|v| v.to_color().ok()).unwrap_or_default()
    }
    pub fn set_type_color(self, ui: &mut Ui, value: impl Into<handles::ColorRef>) {
        handles::write(ui, self.id, "type_color", Into::<handles::ColorRef>::into(value))
    }
    pub fn string_color(self, ui: &Ui) -> aylis::prelude::Color {
        handles::read(ui, self.id, "string_color").and_then(|v| v.to_color().ok()).unwrap_or_default()
    }
    pub fn set_string_color(self, ui: &mut Ui, value: impl Into<handles::ColorRef>) {
        handles::write(ui, self.id, "string_color", Into::<handles::ColorRef>::into(value))
    }
    pub fn number_color(self, ui: &Ui) -> aylis::prelude::Color {
        handles::read(ui, self.id, "number_color").and_then(|v| v.to_color().ok()).unwrap_or_default()
    }
    pub fn set_number_color(self, ui: &mut Ui, value: impl Into<handles::ColorRef>) {
        handles::write(ui, self.id, "number_color", Into::<handles::ColorRef>::into(value))
    }
    pub fn comment_color(self, ui: &Ui) -> aylis::prelude::Color {
        handles::read(ui, self.id, "comment_color").and_then(|v| v.to_color().ok()).unwrap_or_default()
    }
    pub fn set_comment_color(self, ui: &mut Ui, value: impl Into<handles::ColorRef>) {
        handles::write(ui, self.id, "comment_color", Into::<handles::ColorRef>::into(value))
    }
    pub fn function_color(self, ui: &Ui) -> aylis::prelude::Color {
        handles::read(ui, self.id, "function_color").and_then(|v| v.to_color().ok()).unwrap_or_default()
    }
    pub fn set_function_color(self, ui: &mut Ui, value: impl Into<handles::ColorRef>) {
        handles::write(ui, self.id, "function_color", Into::<handles::ColorRef>::into(value))
    }
    pub fn syntax_tokens(self, ui: &Ui) -> Vec<SyntaxToken> {
        SyntaxToken::list_from_text(&handles::text(ui, handles::read(ui, self.id, "syntax_tokens")))
    }
    pub fn set_syntax_tokens(self, ui: &mut Ui, value: &[SyntaxToken]) {
        handles::write(ui, self.id, "syntax_tokens", PropValue::String(SyntaxToken::list_text(value)))
    }
    pub fn line_numbers(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "line_numbers").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_line_numbers(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "line_numbers", value)
    }
    pub fn want_tabs(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "want_tabs").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_want_tabs(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "want_tabs", value)
    }
    pub fn wheel_lines(self, ui: &Ui) -> i64 {
        handles::read(ui, self.id, "wheel_lines").and_then(|v| v.to_i64().ok()).unwrap_or_default()
    }
    pub fn set_wheel_lines(self, ui: &mut Ui, value: i64) {
        handles::write(ui, self.id, "wheel_lines", value)
    }
    pub fn spellcheck(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "spellcheck").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_spellcheck(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "spellcheck", value)
    }
    pub fn autocomplete(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "autocomplete").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_autocomplete(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "autocomplete", value)
    }
    pub fn language(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "language"))
    }
    pub fn set_language(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "language", Into::<String>::into(value))
    }
    pub fn spell_provider(self, ui: &Ui) -> Option<ComponentId> {
        handles::read_ref(ui, self.id, "spell_provider")
    }
    pub fn set_spell_provider(self, ui: &mut Ui, value: impl Into<handles::Ref>) {
        handles::write(ui, self.id, "spell_provider", Into::<handles::Ref>::into(value))
    }
    pub fn keyboard_suggestions(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "keyboard_suggestions").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_keyboard_suggestions(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "keyboard_suggestions", value)
    }
    pub fn keyboard_image_types(self, ui: &Ui) -> Vec<String> {
        handles::read_list(ui, self.id, "keyboard_image_types")
    }
    pub fn set_keyboard_image_types(self, ui: &mut Ui, value: &[impl AsRef<str>]) {
        handles::write(ui, self.id, "keyboard_image_types", handles::list_value(value))
    }
    pub fn text_menu(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "text_menu").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_text_menu(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "text_menu", value)
    }
    pub fn suggest_triggers(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "suggest_triggers"))
    }
    pub fn set_suggest_triggers(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "suggest_triggers", Into::<String>::into(value))
    }
    pub fn highlight_words(self, ui: &Ui) -> Vec<String> {
        handles::read_list(ui, self.id, "highlight_words")
    }
    pub fn set_highlight_words(self, ui: &mut Ui, value: &[impl AsRef<str>]) {
        handles::write(ui, self.id, "highlight_words", handles::list_value(value))
    }
    pub fn line_height(self, ui: &Ui) -> f64 {
        handles::read(ui, self.id, "line_height").and_then(|v| v.to_f64().ok()).unwrap_or_default()
    }
    pub fn set_line_height(self, ui: &mut Ui, value: f64) {
        handles::write(ui, self.id, "line_height", value)
    }
    pub fn selection_gap(self, ui: &Ui) -> f64 {
        handles::read(ui, self.id, "selection_gap").and_then(|v| v.to_f64().ok()).unwrap_or_default()
    }
    pub fn set_selection_gap(self, ui: &mut Ui, value: f64) {
        handles::write(ui, self.id, "selection_gap", value)
    }
    pub fn selection_color(self, ui: &Ui) -> aylis::prelude::Color {
        handles::read(ui, self.id, "selection_color").and_then(|v| v.to_color().ok()).unwrap_or_default()
    }
    pub fn set_selection_color(self, ui: &mut Ui, value: impl Into<handles::ColorRef>) {
        handles::write(ui, self.id, "selection_color", Into::<handles::ColorRef>::into(value))
    }
    pub fn current_line_color(self, ui: &Ui) -> aylis::prelude::Color {
        handles::read(ui, self.id, "current_line_color").and_then(|v| v.to_color().ok()).unwrap_or_default()
    }
    pub fn set_current_line_color(self, ui: &mut Ui, value: impl Into<handles::ColorRef>) {
        handles::write(ui, self.id, "current_line_color", Into::<handles::ColorRef>::into(value))
    }
    pub fn caret_color(self, ui: &Ui) -> aylis::prelude::Color {
        handles::read(ui, self.id, "caret_color").and_then(|v| v.to_color().ok()).unwrap_or_default()
    }
    pub fn set_caret_color(self, ui: &mut Ui, value: impl Into<handles::ColorRef>) {
        handles::write(ui, self.id, "caret_color", Into::<handles::ColorRef>::into(value))
    }
    pub fn caret_width(self, ui: &Ui) -> f64 {
        handles::read(ui, self.id, "caret_width").and_then(|v| v.to_f64().ok()).unwrap_or_default()
    }
    pub fn set_caret_width(self, ui: &mut Ui, value: f64) {
        handles::write(ui, self.id, "caret_width", value)
    }
    pub fn caret_style(self, ui: &Ui) -> aylis::prelude::CaretStyle {
        handles::read_enum::<aylis::prelude::CaretStyle>(ui, self.id, "caret_style")
    }
    pub fn set_caret_style(self, ui: &mut Ui, value: aylis::prelude::CaretStyle) {
        handles::write(ui, self.id, "caret_style", PropValue::enum_value(value))
    }
    pub fn caret_blink(self, ui: &Ui) -> f64 {
        handles::read(ui, self.id, "caret_blink").and_then(|v| v.to_f64().ok()).unwrap_or_default()
    }
    pub fn set_caret_blink(self, ui: &mut Ui, value: f64) {
        handles::write(ui, self.id, "caret_blink", value)
    }
    pub fn on_change(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_change"))
    }
    pub fn set_on_change(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_change", Into::<String>::into(value))
    }
    pub fn on_caret_move(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_caret_move"))
    }
    pub fn set_on_caret_move(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_caret_move", Into::<String>::into(value))
    }
    pub fn on_gutter_click(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_gutter_click"))
    }
    pub fn set_on_gutter_click(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_gutter_click", Into::<String>::into(value))
    }
    pub fn on_bookmarks_change(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_bookmarks_change"))
    }
    pub fn set_on_bookmarks_change(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_bookmarks_change", Into::<String>::into(value))
    }
    pub fn on_line_marks_change(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_line_marks_change"))
    }
    pub fn set_on_line_marks_change(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_line_marks_change", Into::<String>::into(value))
    }
    pub fn on_keyboard_image(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_keyboard_image"))
    }
    pub fn set_on_keyboard_image(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_keyboard_image", Into::<String>::into(value))
    }
    pub fn on_suggest(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_suggest"))
    }
    pub fn set_on_suggest(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_suggest", Into::<String>::into(value))
    }
    pub fn on_suggestion_pick(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_suggestion_pick"))
    }
    pub fn set_on_suggestion_pick(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_suggestion_pick", Into::<String>::into(value))
    }
    pub fn on_hover_word(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_hover_word"))
    }
    pub fn set_on_hover_word(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_hover_word", Into::<String>::into(value))
    }
    pub fn sel_start(self, ui: &Ui) -> i64 {
        handles::read(ui, self.id, "sel_start").and_then(|v| v.to_i64().ok()).unwrap_or_default()
    }
    pub fn set_sel_start(self, ui: &mut Ui, value: i64) {
        handles::write(ui, self.id, "sel_start", value)
    }
    pub fn sel_length(self, ui: &Ui) -> i64 {
        handles::read(ui, self.id, "sel_length").and_then(|v| v.to_i64().ok()).unwrap_or_default()
    }
    pub fn set_sel_length(self, ui: &mut Ui, value: i64) {
        handles::write(ui, self.id, "sel_length", value)
    }
    pub fn sel_text(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "sel_text"))
    }
    pub fn set_sel_text(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "sel_text", Into::<String>::into(value))
    }
    pub fn caret_line(self, ui: &Ui) -> i64 {
        handles::read(ui, self.id, "caret_line").and_then(|v| v.to_i64().ok()).unwrap_or_default()
    }
    pub fn set_caret_line(self, ui: &mut Ui, value: i64) {
        handles::write(ui, self.id, "caret_line", value)
    }
    pub fn caret_column(self, ui: &Ui) -> i64 {
        handles::read(ui, self.id, "caret_column").and_then(|v| v.to_i64().ok()).unwrap_or_default()
    }
    pub fn set_caret_column(self, ui: &mut Ui, value: i64) {
        handles::write(ui, self.id, "caret_column", value)
    }
    pub fn suggestions_open(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "suggestions_open").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn left(self, ui: &Ui) -> f64 {
        handles::read(ui, self.id, "left").and_then(|v| v.to_f64().ok()).unwrap_or_default()
    }
    pub fn set_left(self, ui: &mut Ui, value: f64) {
        handles::write(ui, self.id, "left", value)
    }
    pub fn top(self, ui: &Ui) -> f64 {
        handles::read(ui, self.id, "top").and_then(|v| v.to_f64().ok()).unwrap_or_default()
    }
    pub fn set_top(self, ui: &mut Ui, value: f64) {
        handles::write(ui, self.id, "top", value)
    }
    pub fn width(self, ui: &Ui) -> f64 {
        handles::read(ui, self.id, "width").and_then(|v| v.to_f64().ok()).unwrap_or_default()
    }
    pub fn set_width(self, ui: &mut Ui, value: f64) {
        handles::write(ui, self.id, "width", value)
    }
    pub fn height(self, ui: &Ui) -> f64 {
        handles::read(ui, self.id, "height").and_then(|v| v.to_f64().ok()).unwrap_or_default()
    }
    pub fn set_height(self, ui: &mut Ui, value: f64) {
        handles::write(ui, self.id, "height", value)
    }
    pub fn align(self, ui: &Ui) -> aylis::prelude::Align {
        handles::read_enum::<aylis::prelude::Align>(ui, self.id, "align")
    }
    pub fn set_align(self, ui: &mut Ui, value: aylis::prelude::Align) {
        handles::write(ui, self.id, "align", PropValue::enum_value(value))
    }
    pub fn anchors(self, ui: &Ui) -> aylis::prelude::Anchors {
        handles::read(ui, self.id, "anchors").and_then(|v| <aylis::prelude::Anchors as aylis::core::prop::PropType>::from_value(v).ok()).unwrap_or_default()
    }
    pub fn set_anchors(self, ui: &mut Ui, value: aylis::prelude::Anchors) {
        handles::write(ui, self.id, "anchors", PropValue::from(value))
    }
    pub fn margins(self, ui: &Ui) -> aylis::prelude::Bounds {
        handles::read(ui, self.id, "margins").and_then(|v| v.to_bounds().ok()).unwrap_or_default()
    }
    pub fn set_margins(self, ui: &mut Ui, value: aylis::prelude::Bounds) {
        handles::write(ui, self.id, "margins", value)
    }
    pub fn padding(self, ui: &Ui) -> aylis::prelude::Bounds {
        handles::read(ui, self.id, "padding").and_then(|v| v.to_bounds().ok()).unwrap_or_default()
    }
    pub fn set_padding(self, ui: &mut Ui, value: aylis::prelude::Bounds) {
        handles::write(ui, self.id, "padding", value)
    }
    pub fn visible(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "visible").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_visible(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "visible", value)
    }
    pub fn enabled(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "enabled").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_enabled(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "enabled", value)
    }
    pub fn hit_test(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "hit_test").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_hit_test(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "hit_test", value)
    }
    pub fn clip_children(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "clip_children").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_clip_children(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "clip_children", value)
    }
    pub fn inherit_state(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "inherit_state").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_inherit_state(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "inherit_state", value)
    }
    pub fn translate(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "translate").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_translate(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "translate", value)
    }
    pub fn captures_wheel(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "captures_wheel").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_captures_wheel(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "captures_wheel", value)
    }
    pub fn captures_gesture(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "captures_gesture").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_captures_gesture(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "captures_gesture", value)
    }
    pub fn pan_on_touch(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "pan_on_touch").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_pan_on_touch(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "pan_on_touch", value)
    }
    pub fn can_focus(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "can_focus").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_can_focus(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "can_focus", value)
    }
    pub fn draggable(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "draggable").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_draggable(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "draggable", value)
    }
    pub fn accepts_drops(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "accepts_drops").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_accepts_drops(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "accepts_drops", value)
    }
    pub fn drop_outline(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "drop_outline").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_drop_outline(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "drop_outline", value)
    }
    pub fn accepts_files(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "accepts_files").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_accepts_files(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "accepts_files", value)
    }
    pub fn captures_zoom_wheel(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "captures_zoom_wheel").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_captures_zoom_wheel(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "captures_zoom_wheel", value)
    }
    pub fn drag_data(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "drag_data"))
    }
    pub fn set_drag_data(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "drag_data", Into::<String>::into(value))
    }
    pub fn drag_label(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "drag_label"))
    }
    pub fn set_drag_label(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "drag_label", Into::<String>::into(value))
    }
    pub fn drag_image(self, ui: &Ui) -> Option<ComponentId> {
        handles::read_ref(ui, self.id, "drag_image")
    }
    pub fn set_drag_image(self, ui: &mut Ui, value: impl Into<handles::Ref>) {
        handles::write(ui, self.id, "drag_image", Into::<handles::Ref>::into(value))
    }
    pub fn drop_types(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "drop_types"))
    }
    pub fn set_drop_types(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "drop_types", Into::<String>::into(value))
    }
    pub fn tab_stop(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "tab_stop").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_tab_stop(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "tab_stop", value)
    }
    pub fn cursor(self, ui: &Ui) -> aylis::prelude::CursorShape {
        handles::read_enum::<aylis::prelude::CursorShape>(ui, self.id, "cursor")
    }
    pub fn set_cursor(self, ui: &mut Ui, value: aylis::prelude::CursorShape) {
        handles::write(ui, self.id, "cursor", PropValue::enum_value(value))
    }
    pub fn opacity(self, ui: &Ui) -> f64 {
        handles::read(ui, self.id, "opacity").and_then(|v| v.to_f64().ok()).unwrap_or_default()
    }
    pub fn set_opacity(self, ui: &mut Ui, value: f64) {
        handles::write(ui, self.id, "opacity", value)
    }
    pub fn blend_mode(self, ui: &Ui) -> aylis::prelude::BlendMode {
        handles::read_enum::<aylis::prelude::BlendMode>(ui, self.id, "blend_mode")
    }
    pub fn set_blend_mode(self, ui: &mut Ui, value: aylis::prelude::BlendMode) {
        handles::write(ui, self.id, "blend_mode", PropValue::enum_value(value))
    }
    pub fn effect_invert(self, ui: &Ui) -> f64 {
        handles::read(ui, self.id, "effect_invert").and_then(|v| v.to_f64().ok()).unwrap_or_default()
    }
    pub fn set_effect_invert(self, ui: &mut Ui, value: f64) {
        handles::write(ui, self.id, "effect_invert", value)
    }
    pub fn effect_grayscale(self, ui: &Ui) -> f64 {
        handles::read(ui, self.id, "effect_grayscale").and_then(|v| v.to_f64().ok()).unwrap_or_default()
    }
    pub fn set_effect_grayscale(self, ui: &mut Ui, value: f64) {
        handles::write(ui, self.id, "effect_grayscale", value)
    }
    pub fn effect_sepia(self, ui: &Ui) -> f64 {
        handles::read(ui, self.id, "effect_sepia").and_then(|v| v.to_f64().ok()).unwrap_or_default()
    }
    pub fn set_effect_sepia(self, ui: &mut Ui, value: f64) {
        handles::write(ui, self.id, "effect_sepia", value)
    }
    pub fn effect_brightness(self, ui: &Ui) -> f64 {
        handles::read(ui, self.id, "effect_brightness").and_then(|v| v.to_f64().ok()).unwrap_or_default()
    }
    pub fn set_effect_brightness(self, ui: &mut Ui, value: f64) {
        handles::write(ui, self.id, "effect_brightness", value)
    }
    pub fn effect_contrast(self, ui: &Ui) -> f64 {
        handles::read(ui, self.id, "effect_contrast").and_then(|v| v.to_f64().ok()).unwrap_or_default()
    }
    pub fn set_effect_contrast(self, ui: &mut Ui, value: f64) {
        handles::write(ui, self.id, "effect_contrast", value)
    }
    pub fn effect_saturation(self, ui: &Ui) -> f64 {
        handles::read(ui, self.id, "effect_saturation").and_then(|v| v.to_f64().ok()).unwrap_or_default()
    }
    pub fn set_effect_saturation(self, ui: &mut Ui, value: f64) {
        handles::write(ui, self.id, "effect_saturation", value)
    }
    pub fn effect_hue(self, ui: &Ui) -> f64 {
        handles::read(ui, self.id, "effect_hue").and_then(|v| v.to_f64().ok()).unwrap_or_default()
    }
    pub fn set_effect_hue(self, ui: &mut Ui, value: f64) {
        handles::write(ui, self.id, "effect_hue", value)
    }
    pub fn effect_blur(self, ui: &Ui) -> f64 {
        handles::read(ui, self.id, "effect_blur").and_then(|v| v.to_f64().ok()).unwrap_or_default()
    }
    pub fn set_effect_blur(self, ui: &mut Ui, value: f64) {
        handles::write(ui, self.id, "effect_blur", value)
    }
    pub fn cache_layer(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "cache_layer").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_cache_layer(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "cache_layer", value)
    }
    pub fn rotation(self, ui: &Ui) -> f64 {
        handles::read(ui, self.id, "rotation").and_then(|v| v.to_f64().ok()).unwrap_or_default()
    }
    pub fn set_rotation(self, ui: &mut Ui, value: f64) {
        handles::write(ui, self.id, "rotation", value)
    }
    pub fn scale(self, ui: &Ui) -> f64 {
        handles::read(ui, self.id, "scale").and_then(|v| v.to_f64().ok()).unwrap_or_default()
    }
    pub fn set_scale(self, ui: &mut Ui, value: f64) {
        handles::write(ui, self.id, "scale", value)
    }
    pub fn translate_x(self, ui: &Ui) -> f64 {
        handles::read(ui, self.id, "translate_x").and_then(|v| v.to_f64().ok()).unwrap_or_default()
    }
    pub fn set_translate_x(self, ui: &mut Ui, value: f64) {
        handles::write(ui, self.id, "translate_x", value)
    }
    pub fn translate_y(self, ui: &Ui) -> f64 {
        handles::read(ui, self.id, "translate_y").and_then(|v| v.to_f64().ok()).unwrap_or_default()
    }
    pub fn set_translate_y(self, ui: &mut Ui, value: f64) {
        handles::write(ui, self.id, "translate_y", value)
    }
    pub fn zoom_x(self, ui: &Ui) -> f64 {
        handles::read(ui, self.id, "zoom_x").and_then(|v| v.to_f64().ok()).unwrap_or_default()
    }
    pub fn set_zoom_x(self, ui: &mut Ui, value: f64) {
        handles::write(ui, self.id, "zoom_x", value)
    }
    pub fn zoom_y(self, ui: &Ui) -> f64 {
        handles::read(ui, self.id, "zoom_y").and_then(|v| v.to_f64().ok()).unwrap_or_default()
    }
    pub fn set_zoom_y(self, ui: &mut Ui, value: f64) {
        handles::write(ui, self.id, "zoom_y", value)
    }
    pub fn zoom_origin_x(self, ui: &Ui) -> f64 {
        handles::read(ui, self.id, "zoom_origin_x").and_then(|v| v.to_f64().ok()).unwrap_or_default()
    }
    pub fn set_zoom_origin_x(self, ui: &mut Ui, value: f64) {
        handles::write(ui, self.id, "zoom_origin_x", value)
    }
    pub fn zoom_origin_y(self, ui: &Ui) -> f64 {
        handles::read(ui, self.id, "zoom_origin_y").and_then(|v| v.to_f64().ok()).unwrap_or_default()
    }
    pub fn set_zoom_origin_y(self, ui: &mut Ui, value: f64) {
        handles::write(ui, self.id, "zoom_origin_y", value)
    }
    pub fn aspect_ratio(self, ui: &Ui) -> f64 {
        handles::read(ui, self.id, "aspect_ratio").and_then(|v| v.to_f64().ok()).unwrap_or_default()
    }
    pub fn set_aspect_ratio(self, ui: &mut Ui, value: f64) {
        handles::write(ui, self.id, "aspect_ratio", value)
    }
    pub fn max_width(self, ui: &Ui) -> f64 {
        handles::read(ui, self.id, "max_width").and_then(|v| v.to_f64().ok()).unwrap_or_default()
    }
    pub fn set_max_width(self, ui: &mut Ui, value: f64) {
        handles::write(ui, self.id, "max_width", value)
    }
    pub fn min_width(self, ui: &Ui) -> f64 {
        handles::read(ui, self.id, "min_width").and_then(|v| v.to_f64().ok()).unwrap_or_default()
    }
    pub fn set_min_width(self, ui: &mut Ui, value: f64) {
        handles::write(ui, self.id, "min_width", value)
    }
    pub fn min_height(self, ui: &Ui) -> f64 {
        handles::read(ui, self.id, "min_height").and_then(|v| v.to_f64().ok()).unwrap_or_default()
    }
    pub fn set_min_height(self, ui: &mut Ui, value: f64) {
        handles::write(ui, self.id, "min_height", value)
    }
    pub fn max_height(self, ui: &Ui) -> f64 {
        handles::read(ui, self.id, "max_height").and_then(|v| v.to_f64().ok()).unwrap_or_default()
    }
    pub fn set_max_height(self, ui: &mut Ui, value: f64) {
        handles::write(ui, self.id, "max_height", value)
    }
    pub fn self_align(self, ui: &Ui) -> aylis::prelude::SelfAlign {
        handles::read_enum::<aylis::prelude::SelfAlign>(ui, self.id, "self_align")
    }
    pub fn set_self_align(self, ui: &mut Ui, value: aylis::prelude::SelfAlign) {
        handles::write(ui, self.id, "self_align", PropValue::enum_value(value))
    }
    pub fn auto_size(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "auto_size").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_auto_size(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "auto_size", value)
    }
    pub fn auto_width(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "auto_width").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_auto_width(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "auto_width", value)
    }
    pub fn column_span(self, ui: &Ui) -> i64 {
        handles::read(ui, self.id, "column_span").and_then(|v| v.to_i64().ok()).unwrap_or_default()
    }
    pub fn set_column_span(self, ui: &mut Ui, value: i64) {
        handles::write(ui, self.id, "column_span", value)
    }
    pub fn grid_row(self, ui: &Ui) -> i64 {
        handles::read(ui, self.id, "grid_row").and_then(|v| v.to_i64().ok()).unwrap_or_default()
    }
    pub fn set_grid_row(self, ui: &mut Ui, value: i64) {
        handles::write(ui, self.id, "grid_row", value)
    }
    pub fn grid_column(self, ui: &Ui) -> i64 {
        handles::read(ui, self.id, "grid_column").and_then(|v| v.to_i64().ok()).unwrap_or_default()
    }
    pub fn set_grid_column(self, ui: &mut Ui, value: i64) {
        handles::write(ui, self.id, "grid_column", value)
    }
    pub fn row_span(self, ui: &Ui) -> i64 {
        handles::read(ui, self.id, "row_span").and_then(|v| v.to_i64().ok()).unwrap_or_default()
    }
    pub fn set_row_span(self, ui: &mut Ui, value: i64) {
        handles::write(ui, self.id, "row_span", value)
    }
    pub fn grow(self, ui: &Ui) -> f64 {
        handles::read(ui, self.id, "grow").and_then(|v| v.to_f64().ok()).unwrap_or_default()
    }
    pub fn set_grow(self, ui: &mut Ui, value: f64) {
        handles::write(ui, self.id, "grow", value)
    }
    pub fn shadow(self, ui: &Ui) -> Option<aylis::prelude::Shadow> {
        handles::read_shadow(ui, self.id, "shadow")
    }
    pub fn set_shadow(self, ui: &mut Ui, value: Option<aylis::prelude::Shadow>) {
        handles::write(ui, self.id, "shadow", handles::shadow_value(value))
    }
    pub fn style(self, ui: &Ui) -> CodeEditorStyle {
        handles::read_enum::<CodeEditorStyle>(ui, self.id, "style")
    }
    pub fn set_style(self, ui: &mut Ui, value: CodeEditorStyle) {
        handles::write(ui, self.id, "style", PropValue::enum_value(value))
    }
    pub fn theme(self, ui: &Ui) -> ThemeName {
        handles::read_enum::<ThemeName>(ui, self.id, "theme")
    }
    pub fn set_theme(self, ui: &mut Ui, value: ThemeName) {
        handles::write(ui, self.id, "theme", PropValue::enum_value(value))
    }
    pub fn fill(self, ui: &Ui) -> aylis::prelude::Color {
        handles::read(ui, self.id, "fill").and_then(|v| v.to_color().ok()).unwrap_or_default()
    }
    pub fn set_fill(self, ui: &mut Ui, value: impl Into<handles::ColorRef>) {
        handles::write(ui, self.id, "fill", Into::<handles::ColorRef>::into(value))
    }
    pub fn border_color(self, ui: &Ui) -> aylis::prelude::Color {
        handles::read(ui, self.id, "border_color").and_then(|v| v.to_color().ok()).unwrap_or_default()
    }
    pub fn set_border_color(self, ui: &mut Ui, value: impl Into<handles::ColorRef>) {
        handles::write(ui, self.id, "border_color", Into::<handles::ColorRef>::into(value))
    }
    pub fn text_color(self, ui: &Ui) -> aylis::prelude::Color {
        handles::read(ui, self.id, "text_color").and_then(|v| v.to_color().ok()).unwrap_or_default()
    }
    pub fn set_text_color(self, ui: &mut Ui, value: impl Into<handles::ColorRef>) {
        handles::write(ui, self.id, "text_color", Into::<handles::ColorRef>::into(value))
    }
    pub fn accent_color(self, ui: &Ui) -> aylis::prelude::Color {
        handles::read(ui, self.id, "accent_color").and_then(|v| v.to_color().ok()).unwrap_or_default()
    }
    pub fn set_accent_color(self, ui: &mut Ui, value: impl Into<handles::ColorRef>) {
        handles::write(ui, self.id, "accent_color", Into::<handles::ColorRef>::into(value))
    }
    pub fn success_color(self, ui: &Ui) -> aylis::prelude::Color {
        handles::read(ui, self.id, "success_color").and_then(|v| v.to_color().ok()).unwrap_or_default()
    }
    pub fn set_success_color(self, ui: &mut Ui, value: impl Into<handles::ColorRef>) {
        handles::write(ui, self.id, "success_color", Into::<handles::ColorRef>::into(value))
    }
    pub fn warning_color(self, ui: &Ui) -> aylis::prelude::Color {
        handles::read(ui, self.id, "warning_color").and_then(|v| v.to_color().ok()).unwrap_or_default()
    }
    pub fn set_warning_color(self, ui: &mut Ui, value: impl Into<handles::ColorRef>) {
        handles::write(ui, self.id, "warning_color", Into::<handles::ColorRef>::into(value))
    }
    pub fn danger_color(self, ui: &Ui) -> aylis::prelude::Color {
        handles::read(ui, self.id, "danger_color").and_then(|v| v.to_color().ok()).unwrap_or_default()
    }
    pub fn set_danger_color(self, ui: &mut Ui, value: impl Into<handles::ColorRef>) {
        handles::write(ui, self.id, "danger_color", Into::<handles::ColorRef>::into(value))
    }
    pub fn font_family(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "font_family"))
    }
    pub fn set_font_family(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "font_family", Into::<String>::into(value))
    }
    pub fn font_size(self, ui: &Ui) -> f64 {
        handles::read(ui, self.id, "font_size").and_then(|v| v.to_f64().ok()).unwrap_or_default()
    }
    pub fn set_font_size(self, ui: &mut Ui, value: f64) {
        handles::write(ui, self.id, "font_size", value)
    }
    pub fn font_weight(self, ui: &Ui) -> Option<aylis::prelude::FontWeight> {
        handles::read_enum::<Option<aylis::prelude::FontWeight>>(ui, self.id, "font_weight")
    }
    pub fn set_font_weight(self, ui: &mut Ui, value: Option<aylis::prelude::FontWeight>) {
        handles::write(ui, self.id, "font_weight", PropValue::enum_value(value))
    }
    pub fn font_italic(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "font_italic").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_font_italic(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "font_italic", value)
    }
    pub fn font_underline(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "font_underline").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_font_underline(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "font_underline", value)
    }
    pub fn font_strikeout(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "font_strikeout").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_font_strikeout(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "font_strikeout", value)
    }
    pub fn hint(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "hint"))
    }
    pub fn set_hint(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "hint", Into::<String>::into(value))
    }
    pub fn tag(self, ui: &Ui) -> i64 {
        handles::read(ui, self.id, "tag").and_then(|v| v.to_i64().ok()).unwrap_or_default()
    }
    pub fn set_tag(self, ui: &mut Ui, value: i64) {
        handles::write(ui, self.id, "tag", value)
    }
    pub fn tag_string(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "tag_string"))
    }
    pub fn set_tag_string(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "tag_string", Into::<String>::into(value))
    }
    pub fn accessible_name(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "accessible_name"))
    }
    pub fn set_accessible_name(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "accessible_name", Into::<String>::into(value))
    }
    pub fn popup_menu(self, ui: &Ui) -> Option<ComponentId> {
        handles::read_ref(ui, self.id, "popup_menu")
    }
    pub fn set_popup_menu(self, ui: &mut Ui, value: impl Into<handles::Ref>) {
        handles::write(ui, self.id, "popup_menu", Into::<handles::Ref>::into(value))
    }
    pub fn hover_card(self, ui: &Ui) -> Option<ComponentId> {
        handles::read_ref(ui, self.id, "hover_card")
    }
    pub fn set_hover_card(self, ui: &mut Ui, value: impl Into<handles::Ref>) {
        handles::write(ui, self.id, "hover_card", Into::<handles::Ref>::into(value))
    }
    pub fn hover_delay(self, ui: &Ui) -> f64 {
        handles::read(ui, self.id, "hover_delay").and_then(|v| v.to_f64().ok()).unwrap_or_default()
    }
    pub fn set_hover_delay(self, ui: &mut Ui, value: f64) {
        handles::write(ui, self.id, "hover_delay", value)
    }
    pub fn on_click(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_click"))
    }
    pub fn set_on_click(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_click", Into::<String>::into(value))
    }
    pub fn on_dbl_click(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_dbl_click"))
    }
    pub fn set_on_dbl_click(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_dbl_click", Into::<String>::into(value))
    }
    pub fn on_long_press(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_long_press"))
    }
    pub fn set_on_long_press(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_long_press", Into::<String>::into(value))
    }
    pub fn on_pointer_down(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_pointer_down"))
    }
    pub fn set_on_pointer_down(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_pointer_down", Into::<String>::into(value))
    }
    pub fn on_pointer_down_outside(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_pointer_down_outside"))
    }
    pub fn set_on_pointer_down_outside(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_pointer_down_outside", Into::<String>::into(value))
    }
    pub fn on_child_pointer_down(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_child_pointer_down"))
    }
    pub fn set_on_child_pointer_down(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_child_pointer_down", Into::<String>::into(value))
    }
    pub fn on_pointer_up(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_pointer_up"))
    }
    pub fn set_on_pointer_up(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_pointer_up", Into::<String>::into(value))
    }
    pub fn on_pointer_move(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_pointer_move"))
    }
    pub fn set_on_pointer_move(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_pointer_move", Into::<String>::into(value))
    }
    pub fn on_pointer_enter(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_pointer_enter"))
    }
    pub fn set_on_pointer_enter(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_pointer_enter", Into::<String>::into(value))
    }
    pub fn on_pointer_leave(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_pointer_leave"))
    }
    pub fn set_on_pointer_leave(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_pointer_leave", Into::<String>::into(value))
    }
    pub fn on_pointer_enter_within(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_pointer_enter_within"))
    }
    pub fn set_on_pointer_enter_within(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_pointer_enter_within", Into::<String>::into(value))
    }
    pub fn on_pointer_leave_within(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_pointer_leave_within"))
    }
    pub fn set_on_pointer_leave_within(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_pointer_leave_within", Into::<String>::into(value))
    }
    pub fn on_wheel(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_wheel"))
    }
    pub fn set_on_wheel(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_wheel", Into::<String>::into(value))
    }
    pub fn on_gesture(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_gesture"))
    }
    pub fn set_on_gesture(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_gesture", Into::<String>::into(value))
    }
    pub fn on_swipe(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_swipe"))
    }
    pub fn set_on_swipe(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_swipe", Into::<String>::into(value))
    }
    pub fn on_key_up(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_key_up"))
    }
    pub fn set_on_key_up(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_key_up", Into::<String>::into(value))
    }
    pub fn on_enter(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_enter"))
    }
    pub fn set_on_enter(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_enter", Into::<String>::into(value))
    }
    pub fn on_exit(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_exit"))
    }
    pub fn set_on_exit(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_exit", Into::<String>::into(value))
    }
    pub fn on_resize(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_resize"))
    }
    pub fn set_on_resize(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_resize", Into::<String>::into(value))
    }
    pub fn on_drag_move(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_drag_move"))
    }
    pub fn set_on_drag_move(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_drag_move", Into::<String>::into(value))
    }
    pub fn on_drag_leave(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_drag_leave"))
    }
    pub fn set_on_drag_leave(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_drag_leave", Into::<String>::into(value))
    }
    pub fn on_drag_drop(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_drag_drop"))
    }
    pub fn set_on_drag_drop(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_drag_drop", Into::<String>::into(value))
    }
    pub fn on_drag_end(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_drag_end"))
    }
    pub fn set_on_drag_end(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_drag_end", Into::<String>::into(value))
    }
    pub fn on_files_enter(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_files_enter"))
    }
    pub fn set_on_files_enter(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_files_enter", Into::<String>::into(value))
    }
    pub fn on_files_over(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_files_over"))
    }
    pub fn set_on_files_over(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_files_over", Into::<String>::into(value))
    }
    pub fn on_files_leave(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_files_leave"))
    }
    pub fn set_on_files_leave(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_files_leave", Into::<String>::into(value))
    }
    pub fn on_files_drop(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_files_drop"))
    }
    pub fn set_on_files_drop(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_files_drop", Into::<String>::into(value))
    }
    pub fn cut(self, ui: &mut Ui) -> Result<(), String> {
        handles::try_call(ui, self.id, "cut", &[]).map(|_| ())
    }
    pub fn copy(self, ui: &mut Ui) -> Result<(), String> {
        handles::try_call(ui, self.id, "copy", &[]).map(|_| ())
    }
    pub fn paste(self, ui: &mut Ui) -> Result<(), String> {
        handles::try_call(ui, self.id, "paste", &[]).map(|_| ())
    }
    pub fn insert_text(self, ui: &mut Ui, text: &str) -> Result<(), String> {
        handles::try_call(ui, self.id, "insert_text", &[PropValue::String(text.to_string())]).map(|_| ())
    }
    pub fn show_suggestions(self, ui: &mut Ui, items: Vec<Suggestion>, start: i64) -> Result<(), String> {
        handles::try_call(ui, self.id, "show_suggestions", &[PropValue::String(Suggestion::list_text(&items)), start.into()]).map(|_| ())
    }
    pub fn hide_suggestions(self, ui: &mut Ui) -> Result<(), String> {
        handles::try_call(ui, self.id, "hide_suggestions", &[]).map(|_| ())
    }
    pub fn show_tip(self, ui: &mut Ui, text: &str, index: i64) -> Result<(), String> {
        handles::try_call(ui, self.id, "show_tip", &[PropValue::String(text.to_string()), index.into()]).map(|_| ())
    }
    pub fn hide_tip(self, ui: &mut Ui) -> Result<(), String> {
        handles::try_call(ui, self.id, "hide_tip", &[]).map(|_| ())
    }
    pub fn word_at(self, ui: &mut Ui, index: i64) -> Result<Option<TextRange>, String> {
        let v = handles::try_call(ui, self.id, "word_at", &[index.into()])?;
        Ok(v.to_str().ok().and_then(|t| aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(t).ok()).filter(|j| !j.is_null()).map(|j| TextRange::from_json(&j)))
    }
    pub fn set_highlights(self, ui: &mut Ui, ranges: Vec<TextRange>) -> Result<(), String> {
        handles::try_call(ui, self.id, "set_highlights", &[PropValue::String(TextRange::list_text(&ranges))]).map(|_| ())
    }
    pub fn highlights(self, ui: &mut Ui) -> Result<Vec<TextRange>, String> {
        let v = handles::try_call(ui, self.id, "highlights", &[])?;
        Ok(v.to_str().ok().and_then(|t| aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(t).ok()).and_then(|j| j.as_array().map(|a| a.iter().map(TextRange::from_json).collect())).unwrap_or_default())
    }
    pub fn set_line_colors(self, ui: &mut Ui, lines: Vec<LineColor>) -> Result<(), String> {
        handles::try_call(ui, self.id, "set_line_colors", &[PropValue::String(LineColor::list_text(&lines))]).map(|_| ())
    }
    pub fn line_colors(self, ui: &mut Ui) -> Result<Vec<LineColor>, String> {
        let v = handles::try_call(ui, self.id, "line_colors", &[])?;
        Ok(v.to_str().ok().and_then(|t| aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(t).ok()).and_then(|j| j.as_array().map(|a| a.iter().map(LineColor::from_json).collect())).unwrap_or_default())
    }
    pub fn set_text_styles(self, ui: &mut Ui, styles: Vec<TextStyleRange>) -> Result<(), String> {
        handles::try_call(ui, self.id, "set_text_styles", &[PropValue::String(TextStyleRange::list_text(&styles))]).map(|_| ())
    }
    pub fn text_styles(self, ui: &mut Ui) -> Result<Vec<TextStyleRange>, String> {
        let v = handles::try_call(ui, self.id, "text_styles", &[])?;
        Ok(v.to_str().ok().and_then(|t| aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(t).ok()).and_then(|j| j.as_array().map(|a| a.iter().map(TextStyleRange::from_json).collect())).unwrap_or_default())
    }
    pub fn char_rect(self, ui: &mut Ui, index: i64) -> Result<aylis::prelude::Bounds, String> {
        let v = handles::try_call(ui, self.id, "char_rect", &[index.into()])?;
        Ok(v.to_bounds().unwrap_or_default())
    }
    pub fn text_rects(self, ui: &mut Ui, start: i64, end: i64) -> Result<Vec<TextRect>, String> {
        let v = handles::try_call(ui, self.id, "text_rects", &[start.into(), end.into()])?;
        Ok(v.to_str().ok().and_then(|t| aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(t).ok()).and_then(|j| j.as_array().map(|a| a.iter().map(TextRect::from_json).collect())).unwrap_or_default())
    }
    pub fn index_at_point(self, ui: &mut Ui, x: f64, y: f64) -> Result<i64, String> {
        let v = handles::try_call(ui, self.id, "index_at_point", &[x.into(), y.into()])?;
        Ok(v.to_i64().unwrap_or_default())
    }
    pub fn undo(self, ui: &mut Ui) -> Result<bool, String> {
        let v = handles::try_call(ui, self.id, "undo", &[])?;
        Ok(v.to_bool().unwrap_or_default())
    }
    pub fn redo(self, ui: &mut Ui) -> Result<bool, String> {
        let v = handles::try_call(ui, self.id, "redo", &[])?;
        Ok(v.to_bool().unwrap_or_default())
    }
    pub fn can_undo(self, ui: &mut Ui) -> Result<bool, String> {
        let v = handles::try_call(ui, self.id, "can_undo", &[])?;
        Ok(v.to_bool().unwrap_or_default())
    }
    pub fn can_redo(self, ui: &mut Ui) -> Result<bool, String> {
        let v = handles::try_call(ui, self.id, "can_redo", &[])?;
        Ok(v.to_bool().unwrap_or_default())
    }
    pub fn clear_undo(self, ui: &mut Ui) -> Result<(), String> {
        handles::try_call(ui, self.id, "clear_undo", &[]).map(|_| ())
    }
    pub fn select_all(self, ui: &mut Ui) -> Result<(), String> {
        handles::try_call(ui, self.id, "select_all", &[]).map(|_| ())
    }
    pub fn select(self, ui: &mut Ui, start: i64, end: i64) -> Result<(), String> {
        handles::try_call(ui, self.id, "select", &[start.into(), end.into()]).map(|_| ())
    }
    pub fn add_line(self, ui: &mut Ui, line: &str) -> Result<(), String> {
        handles::try_call(ui, self.id, "add_line", &[PropValue::String(line.to_string())]).map(|_| ())
    }
    pub fn line_count(self, ui: &mut Ui) -> Result<i64, String> {
        let v = handles::try_call(ui, self.id, "line_count", &[])?;
        Ok(v.to_i64().unwrap_or_default())
    }
    pub fn line_text(self, ui: &mut Ui, line: i64) -> Result<String, String> {
        let v = handles::try_call(ui, self.id, "line_text", &[line.into()])?;
        Ok(handles::text(ui, Some(v)))
    }
    pub fn find(self, ui: &mut Ui, query: &str, match_case: bool, whole_word: bool, forward: bool) -> Result<bool, String> {
        let v = handles::try_call(ui, self.id, "find", &[PropValue::String(query.to_string()), match_case.into(), whole_word.into(), forward.into()])?;
        Ok(v.to_bool().unwrap_or_default())
    }
    pub fn replace_all(self, ui: &mut Ui, query: &str, replacement: &str, match_case: bool, whole_word: bool) -> Result<i64, String> {
        let v = handles::try_call(ui, self.id, "replace_all", &[PropValue::String(query.to_string()), PropValue::String(replacement.to_string()), match_case.into(), whole_word.into()])?;
        Ok(v.to_i64().unwrap_or_default())
    }
    pub fn set_focus(self, ui: &mut Ui) -> bool {
        ui.set_focus(self.id)
    }
    pub fn content_height(self, ui: &mut Ui, width: f64) -> Result<f64, String> {
        let v = handles::try_call(ui, self.id, "content_height", &[width.into()])?;
        Ok(v.to_f64().unwrap_or_default())
    }
    pub fn begin_drag_files(self, ui: &mut Ui, paths: &[&str]) -> Result<(), String> {
        handles::try_call(ui, self.id, "begin_drag_files", &[handles::list_value(paths)]).map(|_| ())
    }
}
