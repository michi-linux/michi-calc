//! The keys: what each one is called, what it presses and how it looks.

use gpui::{
    AnyElement, Context, Div, FontWeight, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px, svg,
};

use super::{Calc, assets};
use crate::engine::{Func, Key, Mode, View};

/// How a key is drawn.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Number,
    Operator,
    Primary,
    Function,
    Memory,
    Clear,
}

/// A key: its label, what it presses and how it looks.
pub(super) type Def = (&'static str, Key, Kind);
type Row = &'static [Def];

use Key::*;
use Kind::*;

const MEMORY: Row = &[
    ("MC", Mc, Memory),
    ("MR", Mr, Memory),
    ("MS", Ms, Memory),
    ("M+", Mplus, Memory),
];
const CLEAR: Row = &[("⌫", Back, Clear), ("CE", Ce, Clear), ("C", C, Clear)];
const STANDARD: [Row; 4] = [
    &[
        ("7", Digit(7), Number),
        ("8", Digit(8), Number),
        ("9", Digit(9), Number),
        ("÷", Div, Operator),
        ("√", Fn(Func::Sqrt), Function),
    ],
    &[
        ("4", Digit(4), Number),
        ("5", Digit(5), Number),
        ("6", Digit(6), Number),
        ("×", Mul, Operator),
        ("%", Percent, Function),
    ],
    &[
        ("1", Digit(1), Number),
        ("2", Digit(2), Number),
        ("3", Digit(3), Number),
        ("−", Sub, Operator),
        ("1/x", Fn(Func::Recip), Function),
    ],
    &[
        ("0", Digit(0), Number),
        ("±", Sign, Number),
        (".", Point, Number),
        ("+", Add, Operator),
        ("=", Equals, Primary),
    ],
];

impl Calc {
    pub(super) fn keypad(&self, view: &View, cx: &mut Context<Self>) -> AnyElement {
        match view.mode {
            Mode::Standard => self.standard(view, cx),
            Mode::Scientific => self.scientific(view, cx),
        }
    }

    /// XP's Standard layout: the memory keys in a column on the left under the memory indicator, and beside them
    /// Backspace, CE and C over the five-column grid of digits and operators.
    fn standard(&self, view: &View, cx: &mut Context<Self>) -> AnyElement {
        let p = &self.palette;
        let side = |cell: AnyElement| div().flex().w(px(64.)).child(cell);
        let indicator = div()
            .flex_1()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(8.))
            .border_1()
            .border_color(p.color("hairline"))
            .bg(p.color("panel"))
            .text_size(px(22.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(p.color("accent"))
            .child(if view.memory { "M" } else { "" })
            .into_any_element();
        let line = || div().flex().flex_row().gap(px(6.)).flex_1();
        let mut pad = div().flex().flex_col().gap(px(6.)).flex_1();
        pad = pad.child(line().child(side(indicator)).child(self.key_row(CLEAR, cx).flex_1()));
        for (&(label, key, kind), row) in MEMORY.iter().zip(STANDARD) {
            pad = pad.child(
                line()
                    .child(side(self.key(label, key, kind, cx)))
                    .child(self.key_row(row, cx).flex_1()),
            );
        }
        pad.into_any_element()
    }

    /// The keys side by side, sharing the width; the caller sets the height.
    pub(super) fn key_row(&self, row: &[Def], cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_row()
            .gap(px(6.))
            .children(row.iter().map(|&(label, key, kind)| self.key(label, key, kind, cx)))
    }

    fn key(&self, label: &'static str, key: Key, kind: Kind, cx: &mut Context<Self>) -> AnyElement {
        let p = &self.palette;
        let enabled = self.calc.enabled(key);
        let (fill, text) = match kind {
            Primary => (p.color("accent"), p.color("on_accent")),
            Operator => (p.color("card"), p.color("accent")),
            Function | Memory | Clear => (p.color("panel"), p.color("text_secondary")),
            Number => (p.color("card"), p.color("text")),
        };
        // Backspace and 1/x are icons; every other key is its label.
        let scientific = self.calc.view().mode == Mode::Scientific;
        let icon = match key {
            Back => Some((assets::BACKSPACE, if scientific { 28. } else { 34. })),
            Fn(Func::Recip) => Some((assets::INVERSE, 28.)),
            _ => None,
        };
        // An svg takes its own colour, not its parent's, so the disabled dimming is applied here.
        let ink = if enabled { text } else { p.color("text_tertiary") };
        let glyph = match icon {
            Some((path, size)) => svg().path(path).size(px(size)).text_color(ink).into_any_element(),
            None => label.into_any_element(),
        };
        let base = div()
            .id(SharedString::from(format!("key-{key:?}")))
            .flex_1()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(8.))
            .text_size(px(if kind == Memory { 13. } else { 18. }))
            .bg(fill)
            .text_color(text)
            .child(glyph);
        if !enabled {
            return base
                .bg(p.color("panel"))
                .text_color(p.color("text_tertiary"))
                .into_any_element();
        }
        base.cursor_pointer()
            .hover(|s| s.bg(p.color("card_hover")))
            .active(|s| s.bg(p.color("hairline")))
            .on_click(cx.listener(move |this, _, window, cx| this.press(key, window, cx)))
            .into_any_element()
    }
}
