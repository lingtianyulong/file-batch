use crate::enums::page::Page;
use gpui_kit::assets::IconName;
use gpui_kit::base::{StyledExt, h_flex};
use gpui_kit::component::{Icon, WindowExt, sidebar::*};
use gpui_kit::*;

pub struct PageSelected(pub Page);
// SideMenu 可以发出 PageSelected 事件，用于通知主界面切换到不同的页面
impl EventEmitter<PageSelected> for SideMenu {}

/// 主界面中的侧边菜单
/// 用于显示应用的主菜单和功能模块。
/// 包含应用的主菜单和功能模块的侧边栏。
/// 该侧边栏通常用于显示应用的主要功能模块，如文件管理、设置、帮助等。
/// 它通常包含一个导航菜单，用于快速访问应用的不同功能。

pub struct SideMenu {
    pub selected_page: Page,
}

impl SideMenu {
    pub fn new() -> Self {
        Self {
            selected_page: Page::Files,
        }
    }
}

impl Render for SideMenu {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_row()
            .size_full()
            .items_start()
            .justify_start()
            .child(
                Sidebar::new("main-sider")
                    .w(px(180.))
                    .header(
                        div().w_full().px_3().py_2().child(
                            h_flex()
                                .items_center()
                                .gap_2()
                                .child(img("icon/icon.png").size(px(32.)))
                                .child(
                                    div()
                                        .text_sm()
                                        .font_weight(FontWeight::BOLD)
                                        .child("File Batch"),
                                ),
                        ),
                    )
                    .child(
                        SidebarMenu::new()
                            .child(
                                SidebarMenuItem::new("文件管理")
                                    .icon(IconName::Folder)
                                    .active(self.selected_page == Page::Files)
                                    .on_click(cx.listener(|_, _, _, cx| {
                                        cx.emit(PageSelected(Page::Files));
                                    })),
                            )
                            .child(
                                SidebarMenuItem::new("批量处理")
                                    .icon(IconName::LayoutGrid)
                                    .active(self.selected_page == Page::Batch)
                                    .on_click(cx.listener(|_, _, _, cx| {
                                        cx.emit(PageSelected(Page::Batch));
                                    })),
                            )
                            .child(
                                SidebarMenuItem::new("文件搜索")
                                    .icon(IconName::Search)
                                    .active(self.selected_page == Page::Search)
                                    .on_click(cx.listener(|_, _, _, cx| {
                                        cx.emit(PageSelected(Page::Search));
                                    })),
                            )
                            .child(
                                SidebarMenuItem::new("工具箱")
                                    .icon(IconName::Wrench)
                                    .active(self.selected_page == Page::Tools)
                                    .on_click(cx.listener(|_, _, _, cx| {
                                        cx.emit(PageSelected(Page::Tools));
                                    })),
                            )
                            .child(
                                SidebarMenuItem::new("设置")
                                    .icon(IconName::Settings)
                                    .active(self.selected_page == Page::Setting)
                                    .on_click(cx.listener(|_, _, _, cx| {
                                        cx.emit(PageSelected(Page::Setting));
                                    })),
                            ),
                    )
                    .footer(
                        SidebarFooter::new().child(
                            div()
                                .id("about-button")
                                .justify_center()
                                .items_center()
                                .size_full()
                                .h(px(20.))
                                .h_flex()
                                .child(Icon::new(IconName::Info))
                                .gap_2()
                                .child("关于")
                                .on_click(|_event, window, cx| {
                                    window.open_dialog(cx, |dialog, _, _| {
                                        dialog.title("关于").child("this is about dialog")
                                    });
                                }),
                        ),
                    ),
            )
    }
}
