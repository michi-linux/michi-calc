//! The window: a display, a mode selector and a keypad, all drawn from the theme's tokens.

mod keypad;

use std::process::Command;
use std::sync::OnceLock;

use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement, IntoElement, ParentElement, Render, SharedString,
    StatefulInteractiveElement, Styled, Window, div, px,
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

    fn press(&mut self, key: Key, cx: &mut Context<Self>) {
        self.calc.press(key);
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
        let p = &self.palette;
        let segment = |label: &'static str, mode: Mode| {
            let on = view.mode == mode;
            div()
                .id(label)
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .py(px(6.))
                .rounded(px(7.))
                .cursor_pointer()
                .text_size(px(13.))
                .map(|d| {
                    if on {
                        d.bg(p.color("accent")).text_color(p.color("on_accent")).font_weight(FontWeight::SEMIBOLD)
                    } else {
                        d.text_color(p.color("text_secondary")).hover(|s| s.bg(p.color("card_hover")))
                    }
                })
                .child(label)
                .on_click(cx.listener(move |this, _, _, cx| this.press(Key::SetMode(mode), cx)))
        };
        div()
            .flex()
            .flex_row()
            .gap(px(4.))
            .p(px(4.))
            .rounded(px(10.))
            .bg(p.color("panel"))
            .border_1()
            .border_color(p.color("hairline"))
            .child(segment("Standard", Mode::Standard))
            .child(segment("Scientific", Mode::Scientific))
            .into_any_element()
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
            .child(self.keypad(cx))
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
