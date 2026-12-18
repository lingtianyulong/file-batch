use gpui_kit::*;

pub struct SettingsView {
    auto_start: bool,
}

impl SettingsView {
    pub fn new() -> Self {
        Self { auto_start: false }
    }
}

impl Render for SettingsView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().child(format!("开机启动：{}", self.auto_start))
    }
}
