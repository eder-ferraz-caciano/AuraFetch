
/// Um LocalStorage de um form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocalStorage {
    pub id: ComponentId,
}

impl Handle for LocalStorage {
    fn id(&self) -> ComponentId {
        self.id
    }
}

/// Quem disparou um handler tipado (`sender: LocalStorage`): só um LocalStorage.
impl aylis::prelude::FromSender for LocalStorage {
    fn from_sender(ui: &Ui, id: ComponentId) -> Option<Self> {
        (ui.class_name(id) == Some("LocalStorage")).then_some(Self { id })
    }
}

impl LocalStorage {
    pub fn prefix(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "prefix"))
    }
    pub fn set_prefix(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "prefix", Into::<String>::into(value))
    }
    pub fn read(self, ui: &mut Ui, key: &str, default: &str) -> Result<String, String> {
        let v = handles::try_call(ui, self.id, "read", &[PropValue::String(key.to_string()), PropValue::String(default.to_string())])?;
        Ok(handles::text(ui, Some(v)))
    }
    pub fn write(self, ui: &mut Ui, key: &str, value: &str) -> Result<(), String> {
        handles::try_call(ui, self.id, "write", &[PropValue::String(key.to_string()), PropValue::String(value.to_string())]).map(|_| ())
    }
    pub fn remove(self, ui: &mut Ui, key: &str) -> Result<(), String> {
        handles::try_call(ui, self.id, "remove", &[PropValue::String(key.to_string())]).map(|_| ())
    }
    pub fn contains(self, ui: &mut Ui, key: &str) -> Result<bool, String> {
        let v = handles::try_call(ui, self.id, "contains", &[PropValue::String(key.to_string())])?;
        Ok(v.to_bool().unwrap_or_default())
    }
    pub fn keys(self, ui: &mut Ui) -> Result<Vec<String>, String> {
        let v = handles::try_call(ui, self.id, "keys", &[])?;
        Ok(v.to_list().unwrap_or_default())
    }
    pub fn clear(self, ui: &mut Ui) -> Result<(), String> {
        handles::try_call(ui, self.id, "clear", &[]).map(|_| ())
    }
    pub fn data_dir(self, ui: &mut Ui) -> Result<String, String> {
        let v = handles::try_call(ui, self.id, "data_dir", &[])?;
        Ok(handles::text(ui, Some(v)))
    }
    pub fn cache_dir(self, ui: &mut Ui) -> Result<String, String> {
        let v = handles::try_call(ui, self.id, "cache_dir", &[])?;
        Ok(handles::text(ui, Some(v)))
    }
    pub fn state_dir(self, ui: &mut Ui) -> Result<String, String> {
        let v = handles::try_call(ui, self.id, "state_dir", &[])?;
        Ok(handles::text(ui, Some(v)))
    }
    pub fn content_dir(self, ui: &mut Ui) -> Result<String, String> {
        let v = handles::try_call(ui, self.id, "content_dir", &[])?;
        Ok(handles::text(ui, Some(v)))
    }
    pub fn known_folder(self, ui: &mut Ui, folder: Folder) -> Result<String, String> {
        let v = handles::try_call(ui, self.id, "known_folder", &[PropValue::enum_value(folder)])?;
        Ok(handles::text(ui, Some(v)))
    }
}
