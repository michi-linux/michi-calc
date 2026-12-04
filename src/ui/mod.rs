//! The window: a display, a mode selector and a keypad, all drawn from the theme's tokens.

mod assets;
mod keyboard;
mod keypad;
mod scientific;

use std::process::Command;
use std::sync::OnceLock;

use iced::font::Weight;
use iced::widget::{Space, button, column, container, mouse_area, row, text, tooltip};
use iced::{
    Alignment, Border, Color, Element, Font, Length, Size, Subscription, Task, Theme, clipboard, keyboard as kb, window,
};

use assets::Icon;

use crate::config::Config;
use crate::engine::{Calculator, Key, Mode, View};
use crate::theme::Palette;

pub struct Calc {
    calc: Calculator,
    palette: Palette,
    /// Why the config or theme could not be used, shown until dismissed.
    warning: Option<String>,
}

#[derive(Debug, Clone)]
pub enum Message {
    Press(Key),
    /// A keystroke: the key's name (see `keyboard::name`), the text it typed, and the modifiers that matter.
    KeyDown {
        name: String,
        text: Option<String>,
        ctrl: bool,
        alt: bool,
    },
    Pasted(Option<String>),
    DismissWarning,
    EndStats,
    Drag,
    Close,
}

impl Calc {
    pub fn new(config: &Config, palette: Palette, warning: Option<String>) -> Self {
        let mut calc = Calculator::new();
        calc.set_grouping(config.digit_grouping);
        calc.set_angle(config.angle_unit);
        calc.press(Key::SetMode(config.mode));
        Calc { calc, palette, warning }
    }

    pub fn title(&self) -> String {
        "Calculator".into()
    }

    pub fn theme(&self) -> Theme {
        let p = &self.palette;
        Theme::custom(
            p.name.clone(),
            iced::theme::Palette {
                background: p.color("window"),
                text: p.color("text"),
                primary: p.color("accent"),
                success: p.color("green"),
                warning: p.color("orange"),
                danger: p.color("red"),
            },
        )
    }

    pub fn subscription(&self) -> Subscription<Message> {
        kb::listen().filter_map(|event| match event {
            kb::Event::KeyPressed {
                key,
                modified_key,
                modifiers,
                text,
                ..
            } => Some(Message::KeyDown {
                // The key with Shift and NumLock applied first: the numeric keypad's 7 is Home without them.
                // A key with no name still goes on, since the text it typed may be a calculator key.
                name: keyboard::name(&modified_key)
                    .or_else(|| keyboard::name(&key))
                    .unwrap_or_default(),
                text: text.map(|t| t.to_string()),
                ctrl: modifiers.command(),
                alt: modifiers.alt(),
            }),
            _ => None,
        })
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Press(key) => self.press(key),
            Message::KeyDown { name, text, ctrl, alt } => self.key_down(&name, text.as_deref(), ctrl, alt),
            Message::Pasted(text) => {
                if let Some(text) = text {
                    self.calc.paste(&text);
                }
                Task::none()
            }
            Message::DismissWarning => {
                self.warning = None;
                Task::none()
            }
            Message::EndStats => {
                self.calc.end_stats();
                Task::none()
            }
            Message::Drag => window::oldest().and_then(window::drag),
            Message::Close => window::oldest().and_then(window::close),
        }
    }

    /// Ctrl+C and Ctrl+V copy and paste the display; any other key that has a calculator key presses it.
    fn key_down(&mut self, name: &str, text: Option<&str>, ctrl: bool, alt: bool) -> Task<Message> {
        if ctrl {
            return match name {
                "c" => clipboard::write(self.calc.copy_text()),
                "v" => clipboard::read().map(Message::Pasted),
                "q" | "w" => window::oldest().and_then(window::close),
                other => keyboard::key_for(other, None, true).map_or_else(Task::none, |key| self.press(key)),
            };
        }
        if alt {
            return Task::none();
        }
        keyboard::key_for(name, text, false).map_or_else(Task::none, |key| self.press(key))
    }

    /// Presses `key`; switching mode also resizes the window to fit the other keypad.
    fn press(&mut self, key: Key) -> Task<Message> {
        let before = self.calc.view().mode;
        self.calc.press(key);
        let after = self.calc.view().mode;
        if after == before {
            return Task::none();
        }
        // The minimum first, so the new size is never clamped by the old mode's. The compositor has the last word
        // on the size: a tiling layout sizes the window itself, and winit ignores a resize on a tiled window.
        window::oldest().and_then(move |id| {
            Task::batch([
                window::set_min_size(id, Some(min_size(after))),
                window::resize(id, window_size(after)),
            ])
        })
    }

    pub fn view(&self) -> Element<'_, Message> {
        let view = self.calc.view();
        let p = &self.palette;
        let mut page = column![].spacing(10);
        if let Some(bar) = self.warning_bar() {
            page = page.push(bar);
        }
        page = page.push(self.top_bar(&view)).push(self.display(&view));
        if let Some(bar) = self.stats_bar(&view) {
            page = page.push(bar);
        }
        page = page.push(self.keypad(&view));
        let (fill, ink) = (p.color("window"), p.color("text"));
        container(page)
            .padding(12)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_| container::Style {
                background: Some(fill.into()),
                text_color: Some(ink),
                ..Default::default()
            })
            .into()
    }

    fn warning_bar(&self) -> Option<Element<'static, Message>> {
        let message = self.warning.clone()?;
        let p = &self.palette;
        let (card, edge, soft, ink, hover) = (
            p.color("card"),
            p.color("red"),
            p.color("text_secondary"),
            p.color("text"),
            p.color("red"),
        );
        let dismiss = button(text("×").size(16))
            .padding([0, 6])
            .on_press(Message::DismissWarning)
            .style(move |_, status| button::Style {
                text_color: if status == button::Status::Hovered { hover } else { ink },
                ..button::Style::default()
            });
        Some(
            container(
                row![text(message).size(12).width(Length::Fill), dismiss]
                    .spacing(8)
                    .align_y(Alignment::Center),
            )
            .padding([6, 10])
            .style(move |_| container::Style {
                text_color: Some(soft),
                ..boxed(card, edge, 8.)
            })
            .into(),
        )
    }

    /// The title bar the window draws for itself: the mode toggle, a drag area that moves the window, and a close
    /// button.
    fn top_bar(&self, view: &View) -> Element<'static, Message> {
        let p = &self.palette;
        let hover = p.color("card_hover");
        let ink = over(p.color("text_secondary"), p.color("window"));
        let close = button(container(assets::icon(Icon::Close, 20., ink)).center(32.))
            .padding(0)
            .on_press(Message::Close)
            .style(move |_, status| button::Style {
                background: (status != button::Status::Active).then(|| hover.into()),
                border: iced::border::rounded(10),
                ..button::Style::default()
            });
        row![
            self.mode_toggle(view),
            mouse_area(Space::new().width(Length::Fill).height(32.)).on_press(Message::Drag),
            close,
        ]
        .spacing(8)
        .align_y(Alignment::Center)
        .into()
    }

    /// One toggle that shows the icon of the mode it switches to, as its tooltip says.
    fn mode_toggle(&self, view: &View) -> Element<'static, Message> {
        let p = &self.palette;
        let (icon, other) = match view.mode {
            Mode::Standard => (Icon::ModeScientific, Mode::Scientific),
            Mode::Scientific => (Icon::ModeStandard, Mode::Standard),
        };
        let (panel, hover, edge) = (p.color("panel"), p.color("card_hover"), p.color("hairline"));
        let toggle = button(container(assets::icon(icon, 20., p.color("accent"))).center(32.))
            .padding(0)
            .on_press(Message::Press(Key::SetMode(other)))
            .style(move |_, status| button::Style {
                background: Some(if status == button::Status::Active { panel } else { hover }.into()),
                border: Border {
                    color: edge,
                    width: 1.,
                    radius: 10.into(),
                },
                ..button::Style::default()
            });
        let (card, ink, edge) = (p.color("card"), p.color("text"), p.color("hairline"));
        let tip = container(text(format!("Switch to {} mode", mode_name(other))).size(12))
            .padding([4, 8])
            .style(move |_| container::Style {
                text_color: Some(ink),
                ..boxed(card, edge, 6.)
            });
        tooltip(toggle, tip, tooltip::Position::Bottom).gap(4).into()
    }

    fn display(&self, view: &View) -> Element<'static, Message> {
        let p = &self.palette;
        let (shown, colour) = match view.error {
            Some(message) => (message.to_string(), p.color("red")),
            None => (view.text.clone(), p.color("text")),
        };
        let size = match shown.chars().count() {
            0..=11 => 40.,
            12..=16 => 30.,
            _ => 22.,
        };
        let (soft, accent) = (p.color("text_secondary"), p.color("accent"));
        let memory = if view.memory && view.mode == Mode::Scientific {
            "M"
        } else {
            ""
        };
        let parens = match view.open_parens {
            0 => String::new(),
            n => format!("(={n}"),
        };
        let top = row![
            text(memory)
                .size(16)
                .font(weight(Weight::Semibold))
                .color(accent)
                .width(22.),
            text(parens).size(12).color(accent).width(30.),
            container(text(view.expr.clone()).size(12).color(soft))
                .width(Length::Fill)
                .align_right(Length::Fill)
                .clip(true),
        ]
        .align_y(Alignment::Center)
        .height(18.);
        let main = container(text(shown).size(size).font(weight(Weight::Medium)).color(colour))
            .width(Length::Fill)
            .height(52.)
            .align_right(Length::Fill)
            .align_y(Alignment::Center)
            .clip(true);
        let (panel, edge) = (p.color("panel"), p.color("hairline"));
        container(column![top, main].spacing(2))
            .padding([10, 14])
            .style(move |_| boxed(panel, edge, 10.))
            .into()
    }
}

/// `fg` laid over `bg` as one opaque colour. An icon is tinted with its colour's red, green and blue only, so a
/// translucent text colour has to be blended into the key's own fill to look the way text does.
fn over(fg: Color, bg: Color) -> Color {
    Color::from_rgb(
        fg.r * fg.a + bg.r * (1. - fg.a),
        fg.g * fg.a + bg.g * (1. - fg.a),
        fg.b * fg.a + bg.b * (1. - fg.a),
    )
}

/// A filled box with a one-pixel border and rounded corners.
fn boxed(fill: Color, edge: Color, radius: f32) -> container::Style {
    container::Style {
        background: Some(fill.into()),
        border: Border {
            color: edge,
            width: 1.,
            radius: radius.into(),
        },
        ..Default::default()
    }
}

fn mode_name(mode: Mode) -> &'static str {
    match mode {
        Mode::Standard => "Standard",
        Mode::Scientific => "Scientific",
    }
}

/// The window that fits each mode's keypad.
pub fn window_size(mode: Mode) -> Size {
    match mode {
        Mode::Standard => Size::new(380., 560.),
        Mode::Scientific => Size::new(800., 640.),
    }
}

/// The smallest window each mode's keypad fits in.
pub fn min_size(mode: Mode) -> Size {
    match mode {
        Mode::Standard => Size::new(340., 500.),
        Mode::Scientific => Size::new(720., 560.),
    }
}

/// The desktop's default sans family, as fontconfig resolves it. iced's generic sans-serif is not always the
/// one the desktop is set to.
pub fn system_font() -> Font {
    static FAMILY: OnceLock<Option<&'static str>> = OnceLock::new();
    let family = FAMILY.get_or_init(|| {
        Command::new("fc-match")
            .args(["--format=%{family[0]}", "sans-serif"])
            .output()
            .ok()
            .filter(|out| out.status.success())
            .and_then(|out| String::from_utf8(out.stdout).ok())
            .map(|family| family.trim().to_owned())
            .filter(|family| !family.is_empty())
            // The name is kept for the life of the process, which is what a font name needs.
            .map(|family| &*Box::leak(family.into_boxed_str()))
    });
    family.map_or(Font::DEFAULT, Font::with_name)
}

fn weight(weight: Weight) -> Font {
    Font {
        weight,
        ..system_font()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_translucent_colour_blends_into_the_fill() {
        let white_half = Color::from_rgba(1., 1., 1., 0.5);
        let black = Color::from_rgb(0., 0., 0.);
        assert_eq!(over(white_half, black), Color::from_rgb(0.5, 0.5, 0.5));
        assert_eq!(over(Color::from_rgb(1., 0., 0.), black), Color::from_rgb(1., 0., 0.));
    }
}
