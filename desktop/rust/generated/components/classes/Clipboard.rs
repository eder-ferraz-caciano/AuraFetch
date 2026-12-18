
/// Um Clipboard de um form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clipboard {
    pub id: ComponentId,
}

impl Handle for Clipboard {
    fn id(&self) -> ComponentId {
        self.id
    }
}

/// Quem disparou um handler tipado (`sender: Clipboard`): só um Clipboard.
impl aylis::prelude::FromSender for Clipboard {
    fn from_sender(ui: &Ui, id: ComponentId) -> Option<Self> {
        (ui.class_name(id) == Some("Clipboard")).then_some(Self { id })
    }
}

impl Clipboard {
    pub fn tag(self, ui: &Ui) -> i64 {
        handles::read(ui, self.id, "tag").and_then(|v| v.to_i64().ok()).unwrap_or_default()
    }
    pub fn set_tag(self, ui: &mut Ui, value: i64) {
        handles::write(ui, self.id, "tag", value)
    }
    pub fn copy_text(self, ui: &mut Ui, text: &str) -> Result<bool, String> {
        let v = handles::try_call(ui, self.id, "copy_text", &[PropValue::String(text.to_string())])?;
        Ok(v.to_bool().unwrap_or_default())
    }
    pub fn copy_html(self, ui: &mut Ui, html: &str, text: &str) -> Result<bool, String> {
        let v = handles::try_call(ui, self.id, "copy_html", &[PropValue::String(html.to_string()), PropValue::String(text.to_string())])?;
        Ok(v.to_bool().unwrap_or_default())
    }
    pub fn copy_data(self, ui: &mut Ui, format: &str, data: &str, text: &str) -> Result<bool, String> {
        let v = handles::try_call(ui, self.id, "copy_data", &[PropValue::String(format.to_string()), PropValue::String(data.to_string()), PropValue::String(text.to_string())])?;
        Ok(v.to_bool().unwrap_or_default())
    }
    pub fn copy_image(self, ui: &mut Ui, source: impl Handle) -> Result<bool, String> {
        let v = handles::try_call(ui, self.id, "copy_image", &[PropValue::Component(Some(source.id()))])?;
        Ok(v.to_bool().unwrap_or_default())
    }
    pub fn paste_text(self, ui: &mut Ui) -> Result<String, String> {
        let v = handles::try_call(ui, self.id, "paste_text", &[])?;
        Ok(handles::text(ui, Some(v)))
    }
    pub fn paste_html(self, ui: &mut Ui) -> Result<String, String> {
        let v = handles::try_call(ui, self.id, "paste_html", &[])?;
        Ok(handles::text(ui, Some(v)))
    }
    pub fn paste_data(self, ui: &mut Ui, format: &str) -> Result<String, String> {
        let v = handles::try_call(ui, self.id, "paste_data", &[PropValue::String(format.to_string())])?;
        Ok(handles::text(ui, Some(v)))
    }
    pub fn paste_image(self, ui: &mut Ui, target: impl Handle) -> Result<bool, String> {
        let v = handles::try_call(ui, self.id, "paste_image", &[PropValue::Component(Some(target.id()))])?;
        Ok(v.to_bool().unwrap_or_default())
    }
    pub fn copy_files(self, ui: &mut Ui, paths: &[&str]) -> Result<bool, String> {
        let v = handles::try_call(ui, self.id, "copy_files", &[handles::list_value(paths)])?;
        Ok(v.to_bool().unwrap_or_default())
    }
    pub fn paste_files(self, ui: &mut Ui) -> Result<Vec<String>, String> {
        let v = handles::try_call(ui, self.id, "paste_files", &[])?;
        Ok(v.to_str().unwrap_or_default().split(';').map(str::trim).filter(|s| !s.is_empty()).map(str::to_string).collect())
    }
    pub fn has_format(self, ui: &mut Ui, format: &str) -> Result<bool, String> {
        let v = handles::try_call(ui, self.id, "has_format", &[PropValue::String(format.to_string())])?;
        Ok(v.to_bool().unwrap_or_default())
    }
    pub fn clear(self, ui: &mut Ui) -> Result<(), String> {
        handles::try_call(ui, self.id, "clear", &[]).map(|_| ())
    }
}
