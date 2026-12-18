
use gpui_kit::component::{
    TitleBar,
    button::{Button, ButtonVariants},
    label::Label,
};
use gpui_kit::*;
use crate::components::side_menu::*;

pub struct MainView {
    side_menu: Entity<SideMenu>,
}

impl MainView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            side_menu: cx.new(|_| SideMenu::new()),
        }
    }
}

impl Render for MainView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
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
                    .child(self.side_menu.clone()), // .gap_2()
                                                             // .child(Label::new("Hello, World!"))
                                                             // .child(
                                                             //     Button::new("hello")
                                                             //         .success()
                                                             //         .label("Click me")
                                                             //         .tooltip("Click me to show a tooltip.")
                                                             //         .on_click(|_, _, _| {
                                                             //             println!("Clicked!");
                                                             //         }),
                                                             // ),
            )
    }
}
