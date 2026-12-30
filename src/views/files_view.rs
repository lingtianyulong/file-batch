use crate::components::file_table::FileDataTable;
use gpui_kit::assets::IconName;
use gpui_kit::base::FocusableExt;
use gpui_kit::component::table::TableState;
use gpui_kit::component::{
    Icon, Size,
    button::{Button, ButtonVariants as _},
    input::{Input, InputState},
    tab::{Tab, TabBar},
};
use gpui_kit::{base::StyledExt, *};

#[warn(dead_code)]
pub struct FilesView {
    // 当前选中的 tab 索引
    selected_tab: usize,
    // 搜索关键词
    // search_text: String,
    // // 已选中文件数量
    // selected_count: usize,
    // 输入框状态
    input_path: Entity<InputState>,
    // 搜索输入框状态
    input_search: Entity<InputState>,
    // 文件表格
    file_table: Entity<TableState<FileDataTable>>,
    // file_table_state: Entity<FileDataTableState>,
}

impl FilesView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            selected_tab: 0,
            // search_text: String::new(),
            // selected_count: 0,
            input_path: cx.new(|cx| InputState::new(window, cx).placeholder("计算机")),
            input_search: cx.new(|cx| InputState::new(window, cx).placeholder("搜索")),
            file_table: cx.new(|cx| TableState::new(FileDataTable::new(), window, cx)),
        }
    }
}

impl Render for FilesView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // 用于在 TabBar 的点击回调里回写选中状态
        let view = cx.entity();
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
                    .items_start()
                    .justify_start()
                    .h_flex()
                    .gap_2()
                    .w_full()
                    .child(Button::new("btn-copy").icon(IconName::Copy).label("复制"))
                    .child(
                        Button::new("btn-cut")
                            .icon(IconName::Scissors)
                            .label("剪切"),
                    )
                    .child(Button::new("btn-del").icon(IconName::Delete).label("删除"))
                    .child(
                        Button::new("btn-rename")
                            .icon(IconName::Pencil)
                            .label("重命名"),
                    )
                    .child(
                        Button::new("btn-new")
                            .icon(IconName::FolderPlus)
                            .label("新建文件夹"),
                    )
                    .child(
                        Button::new("btn-zip")
                            .icon(IconName::FolderDot)
                            .label("压缩"),
                    )
                    .child(
                        Button::new("btn-more")
                            .icon(IconName::Ellipsis)
                            .label("更多")
                            .dropdown_caret(true),
                    ),
            )
            .child(
                div()
                    .h(relative(0.5))
                    .items_center()
                    .justify_start()
                    .w_full()
                    .child(self.file_table.clone()),
            )
            .child(
                div()
                    .h_flex()
                    .items_center()
                    .justify_start()
                    .w_full()
                    .child(
                        TabBar::new("tab-bar")
                            .selected_index(self.selected_tab)
                            .underline()
                            .on_click(move |ix, _window, cx| {
                                let ix = *ix;
                                view.update(cx, |this, cx| {
                                    if this.selected_tab != ix {
                                        this.selected_tab = ix;
                                        cx.notify();
                                    }
                                });
                            })
                            .child(
                                Tab::new()
                                    .label("文件详情")
                                    .prefix(Icon::new(IconName::Info)),
                            )
                            .child(
                                Tab::new()
                                    .label("操作日志")
                                    .prefix(Icon::new(IconName::Logs)),
                            )
                            .child(
                                Tab::new()
                                    .label("任务列表")
                                    .prefix(Icon::new(IconName::List)),
                            ),
                    ),
            )
    }
}
