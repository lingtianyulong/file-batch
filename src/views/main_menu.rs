use gpui_kit::base::h_flex;
use gpui_kit::component::{IconName, sidebar::*};
use gpui_kit::*;

/// 主界面中的侧边菜单
/// 用于显示应用的主菜单和功能模块。
/// 包含应用的主菜单和功能模块的侧边栏。
/// 该侧边栏通常用于显示应用的主要功能模块，如文件管理、设置、帮助等。
/// 它通常包含一个导航菜单，用于快速访问应用的不同功能。

pub struct MainMenuView;

impl MainMenuView {
    pub fn new() -> Self {
        Self
    }
}

impl Render for MainMenuView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_row()
            .size_full()
            .items_start()
            .justify_start()
            .child(
                Sidebar::new("main-sider")
                    .header(
                        SidebarHeader::new().child(
                            h_flex()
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
                        // SidebarGroup::new("Main").child(
                        SidebarMenu::new()
                            .child(SidebarMenuItem::new("文件管理").icon(IconName::Folder))
                            .child(SidebarMenuItem::new("设置").icon(IconName::Settings)),
                        // ),
                    )
                    .footer(SidebarFooter::new().child("关于")),
            )
    }
}
