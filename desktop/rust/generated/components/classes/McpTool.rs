
/// Um McpTool de um form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct McpTool {
    pub id: ComponentId,
}

impl Handle for McpTool {
    fn id(&self) -> ComponentId {
        self.id
    }
}

/// Quem disparou um handler tipado (`sender: McpTool`): só um McpTool.
impl aylis::prelude::FromSender for McpTool {
    fn from_sender(ui: &Ui, id: ComponentId) -> Option<Self> {
        (ui.class_name(id) == Some("McpTool")).then_some(Self { id })
    }
}

impl McpTool {
    pub fn tool_name(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "tool_name"))
    }
    pub fn set_tool_name(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "tool_name", Into::<String>::into(value))
    }
    pub fn title(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "title"))
    }
    pub fn set_title(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "title", Into::<String>::into(value))
    }
    pub fn description(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "description"))
    }
    pub fn set_description(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "description", Into::<String>::into(value))
    }
    pub fn params(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "params"))
    }
    pub fn set_params(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "params", Into::<String>::into(value))
    }
    pub fn output_schema(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "output_schema"))
    }
    pub fn set_output_schema(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "output_schema", Into::<String>::into(value))
    }
    pub fn read_only(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "read_only").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_read_only(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "read_only", value)
    }
    pub fn destructive(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "destructive").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_destructive(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "destructive", value)
    }
    pub fn idempotent(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "idempotent").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_idempotent(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "idempotent", value)
    }
    pub fn enabled(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "enabled").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_enabled(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "enabled", value)
    }
}
