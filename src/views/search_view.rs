use gpui_kit::*;

pub struct SearchView;

impl SearchView {
    pub fn new() -> Self {
        Self
    }
}

impl Render for SearchView {
    fn render(&mut self, _: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().flex().flex_col().child("Search 页面")
    }
}
