mod views;
use views::main_view::MainView;

use gpui::{Bounds, WindowBounds, WindowOptions, px, size};
use gpui_kit::*;

fn main() {
    application().with_assets(assets::Assets).run(|cx| {
        init(cx);
        let bounds = Bounds::centered(None, size(px(1200.), px(768.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..WindowOptions::default()
        };

        open_window(options, cx, |window, cx| {
            window.set_window_title("File Batch");
            cx.new(|_| MainView)
        })
        .detach_and_log_err(cx);
    });
}
