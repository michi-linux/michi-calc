//! The window: a display, a mode selector and a keypad, all drawn from the theme's tokens.

mod assets;
mod keyboard;
mod keypad;
mod scientific;

use std::process::Command;
use std::sync::OnceLock;

use gpui::{
    AnyElement, AppContext, ClipboardItem, Context, Decorations, FocusHandle, FontWeight, Hsla, InteractiveElement,
    IntoElement, KeyDownEvent, MouseButton, ParentElement, Pixels, Render, SharedString, Size,
    StatefulInteractiveElement, Styled, Window, WindowControlArea, div, px, size, svg,
};

pub use assets::Assets;

use crate::config::Config;
use crate::engine::{Calculator, Key, Mode, View};
use crate::theme::Palette;

pub struct Calc {
    calc: Calculator,
    palette: Palette,
    /// Why the config or theme could not be used, shown until dismissed.
    warning: Option<String>,
    /// Keeps the keyboard working: the window's keys are read from here.
    focus: FocusHandle,
}

impl Calc {
    pub fn new(config: &Config, palette: Palette, warning: Option<String>, cx: &mut Context<Self>) -> Self {
        let mut calc = Calculator::new();
        calc.set_grouping(config.digit_grouping);
        calc.set_angle(config.angle_unit);
        calc.press(Key::SetMode(config.mode));
        Calc {
            calc,
            palette,
            warning,
            focus: cx.focus_handle(),
        }
    }

    pub fn focus_handle(&self) -> FocusHandle {
        self.focus.clone()
    }

    /// Ctrl+C and Ctrl+V copy and paste the display; any other key that has a calculator key presses it.
    fn key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let k = &event.keystroke;
        if k.modifiers.secondary() {
            match k.key.as_str() {
                "c" => cx.write_to_clipboard(ClipboardItem::new_string(self.calc.copy_text())),
                "v" => {
                    if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text())
                        && self.calc.paste(&text)
                    {
                        cx.notify();
                    }
                }
                "q" | "w" => window.remove_window(),
                other => {
                    if let Some(key) = keyboard::key_for(other, None, true) {
                        self.press(key, window, cx);
                    }
                }
            }
            return;
        }
        if k.modifiers.alt {
            return;
        }
        if let Some(key) = keyboard::key_for(&k.key, k.key_char.as_deref(), false) {
            self.press(key, window, cx);
        }
    }

    /// Presses `key`; switching mode also resizes the window to fit the other keypad.
    fn press(&mut self, key: Key, window: &mut Window, cx: &mut Context<Self>) {
        let before = self.calc.view().mode;
        self.calc.press(key);
        let after = self.calc.view().mode;
        if after != before {
            window.resize(window_size(after));
        }
        // Clicking a key must not take the keyboard away.
        self.focus.focus(window, cx);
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

    /// The top row: the mode toggle, and when the compositor leaves the window without a title bar, a drag area
    /// and a close button to stand in for it.
    fn top_bar(&self, view: &View, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let p = &self.palette;
        let own_bar = matches!(window.window_decorations(), Decorations::Client { .. });
        let mut bar = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(8.))
            .child(self.mode_toggle(view, cx));
        if own_bar {
            bar = bar
                .child(
                    div()
                        .id("drag-area")
                        .h(px(32.))
                        .flex_1()
                        .window_control_area(WindowControlArea::Drag)
                        .on_mouse_down(MouseButton::Left, |_, window, _| window.start_window_move()),
                )
                .child(
                    div()
                        .id("close")
                        .size(px(32.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(10.))
                        .cursor_pointer()
                        .hover(|s| s.bg(p.color("card_hover")))
                        .child(
                            svg()
                                .path(assets::CLOSE)
                                .size(px(20.))
                                .text_color(p.color("text_secondary")),
                        )
                        .on_click(|_, window, _| window.remove_window()),
                );
        }
        bar.into_any_element()
    }

    /// One toggle that shows the icon of the mode it switches to, as its tooltip says.
    fn mode_toggle(&self, view: &View, cx: &mut Context<Self>) -> AnyElement {
        let p = &self.palette;
        let (icon, other) = match view.mode {
            Mode::Standard => (assets::MODE_SCIENTIFIC, Mode::Scientific),
            Mode::Scientific => (assets::MODE_STANDARD, Mode::Standard),
        };
        div()
            .flex()
            .flex_row()
            .child(
                div()
                    .id("mode-toggle")
                    .size(px(32.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(10.))
                    .bg(p.color("panel"))
                    .border_1()
                    .border_color(p.color("hairline"))
                    .cursor_pointer()
                    .hover(|s| s.bg(p.color("card_hover")))
                    .child(svg().path(icon).size(px(20.)).text_color(p.color("accent")))
                    .tooltip({
                        let tip = Tip {
                            text: format!("Switch to {} mode", mode_name(other)).into(),
                            fill: p.color("card"),
                            ink: p.color("text"),
                            edge: p.color("hairline"),
                        };
                        move |_, cx| cx.new(|_| tip.clone()).into()
                    })
                    .on_click(cx.listener(move |this, _, window, cx| this.press(Key::SetMode(other), window, cx))),
            )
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
                    .child(
                        div()
                            .w(px(22.))
                            .text_size(px(16.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.color("accent"))
                            .child(if view.memory && view.mode == Mode::Scientific {
                                "M"
                            } else {
                                ""
                            }),
                    )
                    .child(
                        div()
                            .w(px(30.))
                            .text_color(p.color("accent"))
                            .child(match view.open_parens {
                                0 => String::new(),
                                n => format!("(={n}"),
                            }),
                    )
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .justify_end()
                            .overflow_hidden()
                            .child(view.expr.clone()),
                    ),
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

fn mode_name(mode: Mode) -> &'static str {
    match mode {
        Mode::Standard => "Standard",
        Mode::Scientific => "Scientific",
    }
}

/// A tooltip: one line of text in the theme's colours.
#[derive(Clone)]
struct Tip {
    text: SharedString,
    fill: Hsla,
    ink: Hsla,
    edge: Hsla,
}

impl Render for Tip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .px(px(8.))
            .py(px(4.))
            .rounded(px(6.))
            .border_1()
            .border_color(self.edge)
            .bg(self.fill)
            .text_color(self.ink)
            .text_size(px(12.))
            .child(self.text.clone())
    }
}

impl Render for Calc {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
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
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key_down))
            .children(self.warning_bar(cx))
            .child(self.top_bar(&view, window, cx))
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
