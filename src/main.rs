mod config;
mod engine;
mod theme;
mod ui;

use iced::{Task, window};

fn main() -> iced::Result {
    let (config, config_warning) = config::load();
    let (palette, theme_warning) = theme::load(&config.theme, &config::config_dir().join("themes"));
    let warning = match (config_warning, theme_warning) {
        (Some(a), Some(b)) => Some(format!("{a}. {b}")),
        (a, b) => a.or(b),
    };

    let size = ui::window_size(config.mode);

    iced::application(
        move || (ui::Calc::new(&config, palette.clone(), warning.clone()), Task::none()),
        ui::Calc::update,
        ui::Calc::view,
    )
    .title(ui::Calc::title)
    .theme(ui::Calc::theme)
    .subscription(ui::Calc::subscription)
    .default_font(ui::system_font())
    .window(window::Settings {
        size,
        min_size: Some(ui::min_size()),
        position: window::Position::Centered,
        // Ask the compositor for the title bar; where it declines, winit draws one of its own.
        decorations: true,
        platform_specific: window::settings::PlatformSpecific {
            application_id: "michi-calc".into(),
            ..Default::default()
        },
        ..Default::default()
    })
    .run()
}
