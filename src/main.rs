#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod humanize;
mod options;
mod paths;
mod platform_win;
mod save_info;
mod save_manager;
mod ui;

use gpui::{
    App, AppContext, Application, Bounds, TitlebarOptions, WindowBounds, WindowOptions, px, size,
};

use crate::options::YasmOptions;
use crate::paths::AppPaths;
use crate::ui::app_view::YasmApp;

fn main() {
    let paths = AppPaths::default_system();
    let initial_options = YasmOptions::load_from_file(&paths.options_path());

    Application::new().run(move |cx: &mut App| {
        ui::text_input::bind_keys(cx);

        let bounds = Bounds::centered(None, size(px(450.0), px(580.0)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(size(px(360.0), px(340.0))),
            titlebar: Some(TitlebarOptions {
                title: Some("YASM — NieR: Automata Save Manager".into()),
                appears_transparent: true,
                ..Default::default()
            }),
            is_minimizable: false,
            is_resizable: initial_options.allow_resize,
            ..Default::default()
        };

        cx.open_window(options, |window, cx| cx.new(|cx| YasmApp::new(window, cx)))
            .expect("Failed to open YASM window");
    });
}
