
/// Um ApplicationEvents de um form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ApplicationEvents {
    pub id: ComponentId,
}

impl Handle for ApplicationEvents {
    fn id(&self) -> ComponentId {
        self.id
    }
}

/// Quem disparou um handler tipado (`sender: ApplicationEvents`): só um ApplicationEvents.
impl aylis::prelude::FromSender for ApplicationEvents {
    fn from_sender(ui: &Ui, id: ComponentId) -> Option<Self> {
        (ui.class_name(id) == Some("ApplicationEvents")).then_some(Self { id })
    }
}

impl ApplicationEvents {
    pub fn tag(self, ui: &Ui) -> i64 {
        handles::read(ui, self.id, "tag").and_then(|v| v.to_i64().ok()).unwrap_or_default()
    }
    pub fn set_tag(self, ui: &mut Ui, value: i64) {
        handles::write(ui, self.id, "tag", value)
    }
    pub fn idle_threshold(self, ui: &Ui) -> f64 {
        handles::read(ui, self.id, "idle_threshold").and_then(|v| v.to_f64().ok()).unwrap_or_default()
    }
    pub fn set_idle_threshold(self, ui: &mut Ui, value: f64) {
        handles::write(ui, self.id, "idle_threshold", value)
    }
    pub fn theme_mode(self, ui: &Ui) -> aylis::prelude::ThemeMode {
        handles::read_enum::<aylis::prelude::ThemeMode>(ui, self.id, "theme_mode")
    }
    pub fn set_theme_mode(self, ui: &mut Ui, value: aylis::prelude::ThemeMode) {
        handles::write(ui, self.id, "theme_mode", PropValue::enum_value(value))
    }
    pub fn reduced_motion(self, ui: &Ui) -> aylis::prelude::MotionPreference {
        handles::read_enum::<aylis::prelude::MotionPreference>(ui, self.id, "reduced_motion")
    }
    pub fn set_reduced_motion(self, ui: &mut Ui, value: aylis::prelude::MotionPreference) {
        handles::write(ui, self.id, "reduced_motion", PropValue::enum_value(value))
    }
    pub fn glass_effect(self, ui: &Ui) -> aylis::prelude::GlassEffect {
        handles::read_enum::<aylis::prelude::GlassEffect>(ui, self.id, "glass_effect")
    }
    pub fn set_glass_effect(self, ui: &mut Ui, value: aylis::prelude::GlassEffect) {
        handles::write(ui, self.id, "glass_effect", PropValue::enum_value(value))
    }
    pub fn dialogs_in_window(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "dialogs_in_window").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_dialogs_in_window(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "dialogs_in_window", value)
    }
    pub fn window_icon(self, ui: &Ui) -> aylis::prelude::IconRef {
        aylis::prelude::IconRef::from(handles::text(ui, handles::read(ui, self.id, "window_icon")))
    }
    pub fn set_window_icon(self, ui: &mut Ui, value: impl Into<aylis::prelude::IconRef>) {
        handles::write(ui, self.id, "window_icon", PropValue::String(Into::<aylis::prelude::IconRef>::into(value).into_string()))
    }
    pub fn keep_awake(self, ui: &Ui) -> aylis::prelude::KeepAwake {
        handles::read_enum::<aylis::prelude::KeepAwake>(ui, self.id, "keep_awake")
    }
    pub fn set_keep_awake(self, ui: &mut Ui, value: aylis::prelude::KeepAwake) {
        handles::write(ui, self.id, "keep_awake", PropValue::enum_value(value))
    }
    pub fn crash_minidump(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "crash_minidump").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_crash_minidump(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "crash_minidump", value)
    }
    pub fn on_exception(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_exception"))
    }
    pub fn set_on_exception(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_exception", Into::<String>::into(value))
    }
    pub fn on_terminate(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_terminate"))
    }
    pub fn set_on_terminate(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_terminate", Into::<String>::into(value))
    }
    pub fn on_notification(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_notification"))
    }
    pub fn set_on_notification(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_notification", Into::<String>::into(value))
    }
    pub fn on_suspend(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_suspend"))
    }
    pub fn set_on_suspend(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_suspend", Into::<String>::into(value))
    }
    pub fn on_resume(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_resume"))
    }
    pub fn set_on_resume(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_resume", Into::<String>::into(value))
    }
    pub fn on_background(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_background"))
    }
    pub fn set_on_background(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_background", Into::<String>::into(value))
    }
    pub fn on_foreground(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_foreground"))
    }
    pub fn set_on_foreground(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_foreground", Into::<String>::into(value))
    }
    pub fn on_idle(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_idle"))
    }
    pub fn set_on_idle(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_idle", Into::<String>::into(value))
    }
    pub fn on_appearance_change(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_appearance_change"))
    }
    pub fn set_on_appearance_change(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_appearance_change", Into::<String>::into(value))
    }
    pub fn on_do_not_disturb_change(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_do_not_disturb_change"))
    }
    pub fn set_on_do_not_disturb_change(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_do_not_disturb_change", Into::<String>::into(value))
    }
    pub fn on_network_change(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_network_change"))
    }
    pub fn set_on_network_change(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_network_change", Into::<String>::into(value))
    }
    pub fn on_zoom_change(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_zoom_change"))
    }
    pub fn set_on_zoom_change(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_zoom_change", Into::<String>::into(value))
    }
    pub fn on_devices_change(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_devices_change"))
    }
    pub fn set_on_devices_change(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_devices_change", Into::<String>::into(value))
    }
    pub fn on_session_end(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_session_end"))
    }
    pub fn set_on_session_end(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_session_end", Into::<String>::into(value))
    }
    pub fn on_crash_report(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_crash_report"))
    }
    pub fn set_on_crash_report(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_crash_report", Into::<String>::into(value))
    }
    pub fn on_elevated_exit(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_elevated_exit"))
    }
    pub fn set_on_elevated_exit(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_elevated_exit", Into::<String>::into(value))
    }
    pub fn on_firewall_change(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_firewall_change"))
    }
    pub fn set_on_firewall_change(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_firewall_change", Into::<String>::into(value))
    }
    pub fn start_with_login(self, ui: &mut Ui) -> Result<bool, String> {
        let v = handles::try_call(ui, self.id, "start_with_login", &[])?;
        Ok(v.to_bool().unwrap_or_default())
    }
    pub fn set_start_with_login(self, ui: &mut Ui, on: bool, arguments: &[&str]) -> Result<(), String> {
        handles::try_call(ui, self.id, "set_start_with_login", &[on.into(), handles::list_value(arguments)]).map(|_| ())
    }
    pub fn release_single_instance(self, ui: &mut Ui) -> Result<(), String> {
        handles::try_call(ui, self.id, "release_single_instance", &[]).map(|_| ())
    }
    pub fn send_to_first_instance(self, ui: &mut Ui, arguments: &[&str]) -> Result<(), String> {
        handles::try_call(ui, self.id, "send_to_first_instance", &[handles::list_value(arguments)]).map(|_| ())
    }
    pub fn idle_seconds(self, ui: &mut Ui) -> Result<f64, String> {
        let v = handles::try_call(ui, self.id, "idle_seconds", &[])?;
        Ok(v.to_f64().unwrap_or_default())
    }
    pub fn appearance(self, ui: &mut Ui) -> Result<String, String> {
        let v = handles::try_call(ui, self.id, "appearance", &[])?;
        Ok(handles::text(ui, Some(v)))
    }
    pub fn system_reduced_motion(self, ui: &mut Ui) -> Result<bool, String> {
        let v = handles::try_call(ui, self.id, "system_reduced_motion", &[])?;
        Ok(v.to_bool().unwrap_or_default())
    }
    pub fn do_not_disturb(self, ui: &mut Ui) -> Result<bool, String> {
        let v = handles::try_call(ui, self.id, "do_not_disturb", &[])?;
        Ok(v.to_bool().unwrap_or_default())
    }
    pub fn network_state(self, ui: &mut Ui) -> Result<aylis::prelude::NetworkState, String> {
        let v = handles::try_call(ui, self.id, "network_state", &[])?;
        Ok(v.to_enum::<aylis::prelude::NetworkState>().ok().or_else(|| <aylis::prelude::NetworkState as aylis::prelude::PropEnum>::from_index(0)).expect("enum"))
    }
    pub fn set_zoom_limits(self, ui: &mut Ui, min: f64, max: f64) -> Result<(), String> {
        handles::try_call(ui, self.id, "set_zoom_limits", &[min.into(), max.into()]).map(|_| ())
    }
    pub fn is_elevated(self, ui: &mut Ui) -> Result<bool, String> {
        let v = handles::try_call(ui, self.id, "is_elevated", &[])?;
        Ok(v.to_bool().unwrap_or_default())
    }
    pub fn relaunch_elevated(self, ui: &mut Ui, arguments: &[&str]) -> Result<(), String> {
        handles::try_call(ui, self.id, "relaunch_elevated", &[handles::list_value(arguments)]).map(|_| ())
    }
    pub fn run_elevated(self, ui: &mut Ui, program: &str, arguments: &[&str], hidden: bool) -> Result<(), String> {
        handles::try_call(ui, self.id, "run_elevated", &[PropValue::String(program.to_string()), handles::list_value(arguments), hidden.into()]).map(|_| ())
    }
    pub fn firewall_status(self, ui: &mut Ui) -> Result<Option<FirewallStatus>, String> {
        let v = handles::try_call(ui, self.id, "firewall_status", &[])?;
        Ok(v.to_str().ok().and_then(|t| aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(t).ok()).filter(|j| !j.is_null()).map(|j| FirewallStatus::from_json(&j)))
    }
    pub fn firewall_allow(self, ui: &mut Ui, public: bool) -> Result<(), String> {
        handles::try_call(ui, self.id, "firewall_allow", &[public.into()]).map(|_| ())
    }
    pub fn wake_display(self, ui: &mut Ui) -> Result<(), String> {
        handles::try_call(ui, self.id, "wake_display", &[]).map(|_| ())
    }
    pub fn gpu_usage(self, ui: &mut Ui) -> Result<f64, String> {
        let v = handles::try_call(ui, self.id, "gpu_usage", &[])?;
        Ok(v.to_f64().unwrap_or_default())
    }
    pub fn disk_space(self, ui: &mut Ui, path: &str) -> Result<Option<DiskSpace>, String> {
        let v = handles::try_call(ui, self.id, "disk_space", &[PropValue::String(path.to_string())])?;
        Ok(v.to_str().ok().and_then(|t| aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(t).ok()).filter(|j| !j.is_null()).map(|j| DiskSpace::from_json(&j)))
    }
    pub fn resource_usage(self, ui: &mut Ui) -> Result<Option<ResourceUsage>, String> {
        let v = handles::try_call(ui, self.id, "resource_usage", &[])?;
        Ok(v.to_str().ok().and_then(|t| aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(t).ok()).filter(|j| !j.is_null()).map(|j| ResourceUsage::from_json(&j)))
    }
    pub fn gpus(self, ui: &mut Ui) -> Result<Vec<GpuInfo>, String> {
        let v = handles::try_call(ui, self.id, "gpus", &[])?;
        Ok(v.to_str().ok().and_then(|t| aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(t).ok()).and_then(|j| j.as_array().map(|a| a.iter().map(GpuInfo::from_json).collect())).unwrap_or_default())
    }
}
