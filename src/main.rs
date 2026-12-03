mod config;
mod engine;
mod theme;
mod ui;

use gpui::{App, AppContext, Bounds, TitlebarOptions, WindowBounds, WindowDecorations, WindowOptions, px, size};

fn main() {
    let (config, config_warning) = config::load();
    let (palette, theme_warning) = theme::load(&config.theme, &config::config_dir().join("themes"));
    let warning = match (config_warning, theme_warning) {
        (Some(a), Some(b)) => Some(format!("{a}. {b}")),
        (a, b) => a.or(b),
    };

    gpui_platform::application()
        .with_assets(ui::Assets)
        .run(move |cx: &mut App| {
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    ui::window_size(config.mode),
                    cx,
                ))),
                window_min_size: Some(size(px(340.), px(500.))),
                titlebar: Some(TitlebarOptions {
                    title: Some("Calculator".into()),
                    ..Default::default()
                }),
                app_id: Some("michi-calc".into()),
                // The compositor may promise a title bar and draw none; the app draws its own controls instead.
                window_decorations: Some(WindowDecorations::Client),
                ..Default::default()
            };
            cx.open_window(options, move |window, cx| {
                window.set_window_title("Calculator");
                let calc = cx.new(|cx| ui::Calc::new(&config, palette, warning, cx));
                let focus = calc.read(cx).focus_handle();
                focus.focus(window, cx);
                calc
            })
            .expect("open window");
            cx.activate(true);
        });
}
