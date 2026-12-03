//! The keys: what each one is called, what it presses and how it looks.

use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, SharedString, StatefulInteractiveElement,
    Styled, div, px,
};

use super::Calc;
use crate::engine::{Func, Key};

/// How a key is drawn.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Number,
    Operator,
    Primary,
    Function,
    Memory,
    Clear,
}

type Row = &'static [(&'static str, Key, Kind)];

use Key::*;
use Kind::*;

const MEMORY: Row = &[("MC", Mc, Memory), ("MR", Mr, Memory), ("MS", Ms, Memory), ("M+", Mplus, Memory)];
const CLEAR: Row = &[("⌫", Back, Clear), ("CE", Ce, Clear), ("C", C, Clear)];
const STANDARD: [Row; 4] = [
    &[("7", Digit(7), Number), ("8", Digit(8), Number), ("9", Digit(9), Number), ("÷", Div, Operator), ("√", Fn(Func::Sqrt), Function)],
    &[("4", Digit(4), Number), ("5", Digit(5), Number), ("6", Digit(6), Number), ("×", Mul, Operator), ("%", Percent, Function)],
    &[("1", Digit(1), Number), ("2", Digit(2), Number), ("3", Digit(3), Number), ("−", Sub, Operator), ("1/x", Fn(Func::Recip), Function)],
    &[("0", Digit(0), Number), ("±", Sign, Number), (".", Point, Number), ("+", Add, Operator), ("=", Equals, Primary)],
];

impl Calc {
    pub(super) fn keypad(&self, cx: &mut Context<Self>) -> AnyElement {
        let mut pad = div().flex().flex_col().gap(px(6.)).flex_1();
        pad = pad.child(self.key_row(MEMORY, 34., cx)).child(self.key_row(CLEAR, 40., cx));
        for row in STANDARD {
            pad = pad.child(self.key_row(row, 54., cx));
        }
        pad.into_any_element()
    }

    fn key_row(&self, row: Row, height: f32, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex()
            .flex_row()
            .gap(px(6.))
            .h(px(height))
            .children(row.iter().map(|&(label, key, kind)| self.key(label, key, kind, cx)))
            .into_any_element()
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
            .child(label);
        if !enabled {
            return base.bg(p.color("panel")).text_color(p.color("text_tertiary")).into_any_element();
        }
        base.cursor_pointer()
            .hover(|s| s.bg(p.color("card_hover")))
            .active(|s| s.bg(p.color("hairline")))
            .on_click(cx.listener(move |this, _, _, cx| this.press(key, cx)))
            .into_any_element()
    }
}
