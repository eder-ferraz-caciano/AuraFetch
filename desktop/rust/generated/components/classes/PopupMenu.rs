
/// Um PopupMenu de um form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PopupMenu {
    pub id: ComponentId,
}

impl Handle for PopupMenu {
    fn id(&self) -> ComponentId {
        self.id
    }
}

/// Quem disparou um handler tipado (`sender: PopupMenu`): só um PopupMenu.
impl aylis::prelude::FromSender for PopupMenu {
    fn from_sender(ui: &Ui, id: ComponentId) -> Option<Self> {
        (ui.class_name(id) == Some("PopupMenu")).then_some(Self { id })
    }
}

impl PopupMenu {
    pub fn on_popup(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_popup"))
    }
    pub fn set_on_popup(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_popup", Into::<String>::into(value))
    }
    pub fn on_item_click(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_item_click"))
    }
    pub fn set_on_item_click(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_item_click", Into::<String>::into(value))
    }
    pub fn on_close(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_close"))
    }
    pub fn set_on_close(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_close", Into::<String>::into(value))
    }
    pub fn close(self, ui: &mut Ui) -> Result<(), String> {
        handles::try_call(ui, self.id, "close", &[]).map(|_| ())
    }
}
