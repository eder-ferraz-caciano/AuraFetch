
/// Um MenuItem de um form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MenuItem {
    pub id: ComponentId,
}

impl Handle for MenuItem {
    fn id(&self) -> ComponentId {
        self.id
    }
}

/// Quem disparou um handler tipado (`sender: MenuItem`): só um MenuItem.
impl aylis::prelude::FromSender for MenuItem {
    fn from_sender(ui: &Ui, id: ComponentId) -> Option<Self> {
        (ui.class_name(id) == Some("MenuItem")).then_some(Self { id })
    }
}

impl MenuItem {
    pub fn text(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "text"))
    }
    pub fn set_text(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "text", Into::<String>::into(value))
    }
    pub fn shortcut(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "shortcut"))
    }
    pub fn set_shortcut(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "shortcut", Into::<String>::into(value))
    }
    pub fn enabled(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "enabled").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_enabled(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "enabled", value)
    }
    pub fn checked(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "checked").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_checked(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "checked", value)
    }
    pub fn auto_check(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "auto_check").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_auto_check(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "auto_check", value)
    }
    pub fn group_index(self, ui: &Ui) -> i64 {
        handles::read(ui, self.id, "group_index").and_then(|v| v.to_i64().ok()).unwrap_or_default()
    }
    pub fn set_group_index(self, ui: &mut Ui, value: i64) {
        handles::write(ui, self.id, "group_index", value)
    }
    pub fn icon(self, ui: &Ui) -> aylis::prelude::IconRef {
        aylis::prelude::IconRef::from(handles::text(ui, handles::read(ui, self.id, "icon")))
    }
    pub fn set_icon(self, ui: &mut Ui, value: impl Into<aylis::prelude::IconRef>) {
        handles::write(ui, self.id, "icon", PropValue::String(Into::<aylis::prelude::IconRef>::into(value).into_string()))
    }
    pub fn visible(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "visible").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_visible(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "visible", value)
    }
    pub fn danger(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "danger").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_danger(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "danger", value)
    }
    pub fn header(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "header").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_header(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "header", value)
    }
    pub fn content(self, ui: &Ui) -> Option<ComponentId> {
        handles::read_ref(ui, self.id, "content")
    }
    pub fn set_content(self, ui: &mut Ui, value: impl Into<handles::Ref>) {
        handles::write(ui, self.id, "content", Into::<handles::Ref>::into(value))
    }
    pub fn on_click(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_click"))
    }
    pub fn set_on_click(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_click", Into::<String>::into(value))
    }
}
