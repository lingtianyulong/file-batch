use crate::components::side_menu::*;
use crate::enums::page::*;
use gpui_kit::component::TitleBar;
use gpui_kit::*;

pub struct MainView {
    current_page: Page,
    side_menu: Entity<SideMenu>,
}

impl MainView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        // 初始化侧边菜单
        let menu = cx.new(|_| SideMenu::new());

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

        Self {
            current_page: Page::Files,
            side_menu: menu,
        }
    }

    fn render_page(&mut self, _cx: &mut Context<Self>) -> impl IntoElement {
        match self.current_page {
            Page::Files => div().child("Files 页面"),
            Page::Batch => div().child("Batch 页面"),
            Page::Search => div().child("Search 页面"),
            Page::Tools => div().child("Tools 页面"),
            Page::Setting => div().child("Setting 页面"),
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
                    .items_center()
                    .justify_center()
                    // 主界面中的 siderbar view
                    .child(self.side_menu.clone())
                    .child(div().flex_1().h_full().p_4().child(self.render_page(cx))),
            )
    }
}
