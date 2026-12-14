mod views;
use views::main_view::MainView;

use std::borrow::Cow;

use gpui::{Bounds, WindowBounds, px, size};
use gpui_kit::component::TitleBar;
use gpui_kit::prelude::*;
use gpui_kit::*;

/// Application asset source.
///
/// Serves the app's own files (such as the window icon) and falls back to the
/// GPUI Kit component icon bundle for everything else.
#[derive(Clone, Copy, Debug, Default)]
struct AppAssets;

impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        match path {
            "icon/icon.png" => Ok(Some(Cow::Borrowed(include_bytes!(
                "../assets/icon/icon.png"
            )))),
            _ => gpui_kit::assets::Assets.load(path),
        }
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        gpui_kit::assets::Assets.list(path)
    }
}

fn main() {
    application().with_assets(AppAssets).run(|cx| {
        init(cx);
        let bounds = Bounds::centered(None, size(px(1200.), px(768.)), cx);
        let mut options = TitleBar::window_options();
        options.window_bounds = Some(WindowBounds::Windowed(bounds));
        // options.window_bounds = Some(WindowBounds::Windowed(bounds));
        // let options = WindowOptions {
        //     window_bounds: Some(WindowBounds::Windowed(bounds)),
        //     ..WindowOptions::default()
        //     ..TitileBar::window_options()
        // };

        open_window(options, cx, |window, cx| {
            window.set_window_title("File Batch");
            cx.new(|_| MainView::new())
        })
        .detach_and_log_err(cx);
    });
}
