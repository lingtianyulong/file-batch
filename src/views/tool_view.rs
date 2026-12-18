use gpui_kit::*;

pub struct ToolView;

impl ToolView {
    pub fn new() -> Self {
        Self
    }
}

impl Render for ToolView {
    fn render(&mut self, _: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().flex().flex_col().child("Tools 页面")
    }
}
