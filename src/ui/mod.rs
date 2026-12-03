//! The window: a display, a mode selector and a keypad, all drawn from the theme's tokens.

mod keyboard;
mod keypad;
mod scientific;

use std::process::Command;
use std::sync::OnceLock;

use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement, IntoElement, ParentElement, Pixels, Render, SharedString,
    Size, StatefulInteractiveElement, Styled, Window, div, px, size,
};

use crate::config::Config;
use crate::engine::{Calculator, Key, Mode, View};
use crate::theme::Palette;

pub struct Calc {
    calc: Calculator,
    palette: Palette,
    /// Why the config or theme could not be used, shown until dismissed.
    warning: Option<String>,
}

impl Calc {
    pub fn new(config: &Config, palette: Palette, warning: Option<String>) -> Self {
        let mut calc = Calculator::new();
        calc.set_grouping(config.digit_grouping);
        calc.press(Key::SetMode(config.mode));
        calc.press(Key::SetAngle(config.angle_unit));
        Calc { calc, palette, warning }
    }

    /// Presses `key`; switching mode also resizes the window to fit the other keypad.
    fn press(&mut self, key: Key, window: &mut Window, cx: &mut Context<Self>) {
        self.calc.press(key);
        if let Key::SetMode(mode) = key {
            window.resize(window_size(mode));
        }
        cx.notify();
    }

    fn warning_bar(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let message = self.warning.clone()?;
        let p = &self.palette;
        Some(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.))
                .px(px(10.))
                .py(px(6.))
                .rounded(px(8.))
                .bg(p.color("card"))
                .border_1()
                .border_color(p.color("red"))
                .text_size(px(12.))
                .text_color(p.color("text_secondary"))
                .child(div().flex_1().child(message))
                .child(
                    div()
                        .id("dismiss-warning")
                        .cursor_pointer()
                        .px(px(6.))
                        .text_color(p.color("text"))
                        .hover(|s| s.text_color(p.color("red")))
                        .child("×")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.warning = None;
                            cx.notify();
                        })),
                )
                .into_any_element(),
        )
    }

    fn mode_selector(&self, view: &View, cx: &mut Context<Self>) -> AnyElement {
        let items = [
            ("Standard", Key::SetMode(Mode::Standard), view.mode == Mode::Standard),
            ("Scientific", Key::SetMode(Mode::Scientific), view.mode == Mode::Scientific),
        ];
        self.segmented(&items, cx)
    }

    fn display(&self, view: &View) -> AnyElement {
        let p = &self.palette;
        let (text, colour) = match view.error {
            Some(message) => (message.to_string(), p.color("red")),
            None => (view.text.clone(), p.color("text")),
        };
        let size = match text.chars().count() {
            0..=11 => 40.,
            12..=16 => 30.,
            _ => 22.,
        };
        div()
            .flex()
            .flex_col()
            .gap(px(2.))
            .px(px(14.))
            .py(px(10.))
            .rounded(px(10.))
            .bg(p.color("panel"))
            .border_1()
            .border_color(p.color("hairline"))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .h(px(18.))
                    .text_size(px(12.))
                    .text_color(p.color("text_secondary"))
                    .child(div().w(px(18.)).text_color(p.color("accent")).child(if view.memory { "M" } else { "" }))
                    .child(div().w(px(30.)).text_color(p.color("accent")).child(match view.open_parens {
                        0 => String::new(),
                        n => format!("(={n}"),
                    }))
                    .child(div().flex_1().flex().justify_end().overflow_hidden().child(view.expr.clone())),
            )
            .child(
                div()
                    .h(px(52.))
                    .flex()
                    .items_center()
                    .justify_end()
                    .overflow_hidden()
                    .text_size(px(size))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(colour)
                    .child(text),
            )
            .into_any_element()
    }
}

impl Render for Calc {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = self.calc.view();
        let p = &self.palette;
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(10.))
            .p(px(12.))
            .bg(p.color("window"))
            .text_color(p.color("text"))
            .font_family(system_sans())
            .children(self.warning_bar(cx))
            .child(self.mode_selector(&view, cx))
            .child(self.display(&view))
            .children(self.stats_bar(&view, cx))
            .child(self.keypad(&view, cx))
    }
}

/// The window that fits each mode's keypad.
pub fn window_size(mode: Mode) -> Size<Pixels> {
    match mode {
        Mode::Standard => size(px(380.), px(560.)),
        Mode::Scientific => size(px(800.), px(640.)),
    }
}

/// The desktop's default sans family, as fontconfig resolves it; gpui's own system-font name maps to a fixed
/// family on Linux.
fn system_sans() -> SharedString {
    static FAMILY: OnceLock<SharedString> = OnceLock::new();
    FAMILY
        .get_or_init(|| {
            Command::new("fc-match")
                .args(["--format=%{family[0]}", "sans-serif"])
                .output()
                .ok()
                .filter(|out| out.status.success())
                .and_then(|out| String::from_utf8(out.stdout).ok())
                .filter(|family| !family.trim().is_empty())
                .map_or_else(|| ".SystemUIFont".into(), |family| family.trim().to_owned().into())
        })
        .clone()
}
