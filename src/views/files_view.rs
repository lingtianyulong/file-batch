use gpui_kit::{base::StyledExt, *};

pub struct FilesView {
    // 搜索关键词
    search_text: String,

    // 已选中文件数量
    selected_count: usize,
}

impl FilesView {
    pub fn new() -> Self {
        Self {
            search_text: String::new(),
            selected_count: 0,
        }
    }
}

impl Render for FilesView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .v_flex()
            .size_full()
            .gap_3()
            .child(div().child("文件管理"))
            .child(div().child(format!("搜索关键词：{}", self.search_text)))
            .child(div().child(format!("已选择文件：{}", self.selected_count)))
    }
}
