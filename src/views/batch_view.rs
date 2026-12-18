use gpui_kit::*;

pub struct BatchView;

impl BatchView {
    pub fn new() -> Self {
        Self
    }
}

impl Render for BatchView {
    fn render(&mut self, _: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().flex().flex_col().child("Batch 页面")
    }
}
