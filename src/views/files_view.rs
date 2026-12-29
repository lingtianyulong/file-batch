use gpui_kit::assets::IconName;
use gpui_kit::base::FocusableExt;
use gpui_kit::component::{
    Icon, Size,
    button::{Button, ButtonVariants as _},
    collapsible::Collapsible,
    input::{Input, InputState},
};
use gpui_kit::{base::StyledExt, *};

pub struct FilesView {
    // 搜索关键词
    search_text: String,
    // 已选中文件数量
    selected_count: usize,
    // 输入框状态
    input_path: Entity<InputState>,
    // 搜索输入框状态
    input_search: Entity<InputState>,
}

impl FilesView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            search_text: String::new(),
            selected_count: 0,
            input_path: cx.new(|cx| InputState::new(window, cx).placeholder("计算机")),
            input_search: cx.new(|cx| InputState::new(window, cx).placeholder("搜索")),
        }
    }
}

impl Render for FilesView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .v_flex()
            .size_full()
            .items_start()
            .justify_start()
            .gap_3()
            .child(
                div()
                    .items_start()
                    .justify_start()
                    .h_flex()
                    .gap_2()
                    .w_full()
                    .child(
                        div()
                            .items_start()
                            .justify_center()
                            .h_flex()
                            .gap_1()
                            .child(Button::new("btn-back").icon(IconName::ArrowLeft).ghost())
                            .child(Button::new("btn-front").icon(IconName::ArrowRight).ghost())
                            .child(Button::new("btn-up").icon(IconName::ArrowUp).ghost()),
                    )
                    .child(
                        div()
                            .w(relative(0.5))
                            .items_center()
                            .justify_center()
                            .h_flex()
                            .child(
                                Input::new(&self.input_path)
                                    .w_full()
                                    .focus_ring(false)
                                    .aria_label("label")
                                    .prefix(Icon::new(IconName::Monitor)),
                            ),
                    )
                    .gap_4()
                    .child(
                        div()
                            .w(relative(0.5))
                            .items_center()
                            .gap_2()
                            .h_flex()
                            .child(
                                Input::new(&self.input_search)
                                    .flex_1()
                                    .aria_label("search")
                                    .focus_ring(false)
                                    .suffix(
                                        Button::new("btn-search")
                                            .icon(IconName::Search)
                                            .ghost()
                                            .mr(-Size::default().input_px()), // 搜索框使用默认尺寸，组件会在后缀右侧保留 10 像素，给搜索按钮加一个等量的负右边距
                                    ),
                            )
                            .child(Button::new("btn-set").icon(IconName::Settings).ghost())
                            .child(Button::new("btn-info").icon(IconName::Info).ghost()),
                    ),
            )
            .child(
                div()
                    .items_center()
                    .child(format!("搜索关键词：{}", self.search_text)),
            )
            .child(
                div()
                    .items_center()
                    .child(format!("已选择文件：{}", self.selected_count)),
            )
    }
}
