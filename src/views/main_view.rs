use crate::components::side_menu::*;
use crate::enums::page::*;
use gpui_kit::component::TitleBar;
use gpui_kit::*;

use crate::views::batch_view::BatchView;
use crate::views::files_view::FilesView;
use crate::views::search_view::SearchView;
use crate::views::setting_view::SettingsView;
use crate::views::tool_view::ToolView;

pub struct MainView {
    current_page: Page,
    files_view: Entity<FilesView>,
    settings_view: Entity<SettingsView>,
    batch_view: Entity<BatchView>,
    search_view: Entity<SearchView>,
    tool_view: Entity<ToolView>,
    side_menu: Entity<SideMenu>,
}

impl MainView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        // 初始化侧边菜单
        let menu = cx.new(|_| SideMenu::new(Page::Files));

        // 订阅侧边菜单的 PageSelected 事件
        let menu_event = menu.clone();

        cx.subscribe(&menu, move |this, _, event: &PageSelected, cx| {
            // 更新当前页面
            this.current_page = event.0;
            // 同步 SideMenu 选中状态
            menu_event.update(cx, |m, cx| {
                m.selected_page = event.0;
                cx.notify();
            });

            // 通知主界面更新
            cx.notify();
        })
        .detach();

        // let window = cx.window();
        Self {
            current_page: Page::Files,
            files_view: cx.new(|cx| FilesView::new(window, cx)),
            settings_view: cx.new(|_| SettingsView::new()),
            batch_view: cx.new(|_| BatchView::new()),
            search_view: cx.new(|_| SearchView::new()),
            tool_view: cx.new(|_| ToolView::new()),
            side_menu: menu,
        }
    }

    fn render_page(&mut self, _cx: &mut Context<Self>) -> AnyView {
        match self.current_page {
            Page::Files => self.files_view.clone().into(),
            Page::Setting => self.settings_view.clone().into(),
            Page::Batch => self.batch_view.clone().into(),
            Page::Search => self.search_view.clone().into(),
            Page::Tools => self.tool_view.clone().into(),
        }
    }
}

impl Render for MainView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(0xf5f6f8))
            .child(
                TitleBar::new().child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(img("icon/icon.png").size(px(16.)))
                        .child(div().text_sm().font_weight(FontWeight::SEMIBOLD))
                        .child("File Batch"),
                ),
            )
            .child(
                // 主界面
                div()
                    .flex()
                    .flex_row()
                    .size_full()
                    .bg(rgb(0xffffff))
                    // 左侧：侧边菜单
                    .child(self.side_menu.clone())
                    // 右侧：页面内容，占满剩余宽度并左上对齐
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .h_full()
                            .items_start()
                            .justify_start()
                            .p_4()
                            .child(self.render_page(cx)),
                    ),
            )
    }
}
