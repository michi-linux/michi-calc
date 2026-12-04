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
    let min_size = ui::min_size(config.mode);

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
        min_size: Some(min_size),
        position: window::Position::Centered,
        // No compositor decorations: the window draws its own bar, which also drags it.
        decorations: false,
        platform_specific: window::settings::PlatformSpecific {
            application_id: "io.github.michilinux.MichiCalc".into(),
            ..Default::default()
        },
        ..Default::default()
    })
    .run()
}
