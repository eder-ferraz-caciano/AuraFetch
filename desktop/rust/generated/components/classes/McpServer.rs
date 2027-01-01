
/// Um McpServer de um form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct McpServer {
    pub id: ComponentId,
}

impl Handle for McpServer {
    fn id(&self) -> ComponentId {
        self.id
    }
}

/// Quem disparou um handler tipado (`sender: McpServer`): só um McpServer.
impl aylis::prelude::FromSender for McpServer {
    fn from_sender(ui: &Ui, id: ComponentId) -> Option<Self> {
        (ui.class_name(id) == Some("McpServer")).then_some(Self { id })
    }
}

impl McpServer {
    pub fn active(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "active").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_active(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "active", value)
    }
    pub fn port(self, ui: &Ui) -> i64 {
        handles::read(ui, self.id, "port").and_then(|v| v.to_i64().ok()).unwrap_or_default()
    }
    pub fn set_port(self, ui: &mut Ui, value: i64) {
        handles::write(ui, self.id, "port", value)
    }
    pub fn allow_network(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "allow_network").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_allow_network(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "allow_network", value)
    }
    pub fn require_token(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "require_token").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_require_token(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "require_token", value)
    }
    pub fn token_env(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "token_env"))
    }
    pub fn set_token_env(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "token_env", Into::<String>::into(value))
    }
    pub fn server_name(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "server_name"))
    }
    pub fn set_server_name(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "server_name", Into::<String>::into(value))
    }
    pub fn server_version(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "server_version"))
    }
    pub fn set_server_version(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "server_version", Into::<String>::into(value))
    }
    pub fn instructions(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "instructions"))
    }
    pub fn set_instructions(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "instructions", Into::<String>::into(value))
    }
    pub fn expose_ui(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "expose_ui").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_expose_ui(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "expose_ui", value)
    }
    pub fn read_only(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "read_only").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_read_only(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "read_only", value)
    }
    pub fn forms(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "forms"))
    }
    pub fn set_forms(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "forms", Into::<String>::into(value))
    }
    pub fn call_timeout(self, ui: &Ui) -> f64 {
        handles::read(ui, self.id, "call_timeout").and_then(|v| v.to_f64().ok()).unwrap_or_default()
    }
    pub fn set_call_timeout(self, ui: &mut Ui, value: f64) {
        handles::write(ui, self.id, "call_timeout", value)
    }
    pub fn on_result(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_result"))
    }
    pub fn set_on_result(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_result", Into::<String>::into(value))
    }
    pub fn on_error(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_error"))
    }
    pub fn set_on_error(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_error", Into::<String>::into(value))
    }
    pub fn url(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "url"))
    }
    pub fn set_url(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "url", Into::<String>::into(value))
    }
    pub fn running(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "running").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_running(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "running", value)
    }
    pub fn last_error(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "last_error"))
    }
    pub fn set_last_error(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "last_error", Into::<String>::into(value))
    }
    pub fn token(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "token"))
    }
    pub fn set_token(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "token", Into::<String>::into(value))
    }
    pub fn client_command(self, ui: &mut Ui) -> Result<String, String> {
        let v = handles::try_call(ui, self.id, "client_command", &[])?;
        Ok(handles::text(ui, Some(v)))
    }
    pub fn stdio_config(self, ui: &mut Ui) -> Result<String, String> {
        let v = handles::try_call(ui, self.id, "stdio_config", &[])?;
        Ok(handles::text(ui, Some(v)))
    }
    pub fn notify_lists_changed(self, ui: &mut Ui) -> Result<(), String> {
        handles::try_call(ui, self.id, "notify_lists_changed", &[]).map(|_| ())
    }
}
