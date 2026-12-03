//! Scientific mode: XP's key grid, the base and angle selectors, Inv and Hyp, and the statistics strip.

use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, SharedString, StatefulInteractiveElement,
    Styled, div, px,
};

use super::Calc;
use super::keypad::{Def, Kind};
use crate::engine::number;
use crate::engine::{Angle, Base, Func, Key, View};

use Key::*;
use Kind::*;

/// XP's Scientific grid: five rows, each in five groups (statistics, functions, memory, numbers, logic).
const GRID: [[&[Def]; 5]; 5] = [
    [
        &[("Sta", Sta, Function)],
        &[("F-E", Fe, Function), ("(", Open, Function), (")", Close, Function)],
        &[("MC", Mc, Memory)],
        &[
            ("7", Digit(7), Number),
            ("8", Digit(8), Number),
            ("9", Digit(9), Number),
            ("÷", Div, Operator),
        ],
        &[("Mod", Mod, Operator), ("And", And, Operator)],
    ],
    [
        &[("Ave", Ave, Function)],
        &[
            ("dms", Dms, Function),
            ("Exp", Exp, Function),
            ("ln", Fn(Func::Ln), Function),
        ],
        &[("MR", Mr, Memory)],
        &[
            ("4", Digit(4), Number),
            ("5", Digit(5), Number),
            ("6", Digit(6), Number),
            ("×", Mul, Operator),
        ],
        &[("Or", Or, Operator), ("Xor", Xor, Operator)],
    ],
    [
        &[("Sum", Sum, Function)],
        &[
            ("sin", Fn(Func::Sin), Function),
            ("xʸ", Fn(Func::XPowY), Function),
            ("log", Fn(Func::Log), Function),
        ],
        &[("MS", Ms, Memory)],
        &[
            ("1", Digit(1), Number),
            ("2", Digit(2), Number),
            ("3", Digit(3), Number),
            ("−", Sub, Operator),
        ],
        &[("Lsh", Lsh, Operator), ("Not", Not, Function)],
    ],
    [
        &[("s", S, Function)],
        &[
            ("cos", Fn(Func::Cos), Function),
            ("x³", Fn(Func::Cube), Function),
            ("n!", Fn(Func::Fact), Function),
        ],
        &[("M+", Mplus, Memory)],
        &[
            ("0", Digit(0), Number),
            ("±", Sign, Number),
            (".", Point, Number),
            ("+", Add, Operator),
        ],
        &[("=", Equals, Primary), ("Int", Int, Function)],
    ],
    [
        &[("Dat", Dat, Function)],
        &[
            ("tan", Fn(Func::Tan), Function),
            ("x²", Fn(Func::Square), Function),
            ("1/x", Fn(Func::Recip), Function),
        ],
        &[("π", Pi, Function)],
        &[
            ("A", Digit(10), Number),
            ("B", Digit(11), Number),
            ("C", Digit(12), Number),
            ("D", Digit(13), Number),
        ],
        &[("E", Digit(14), Number), ("F", Digit(15), Number)],
    ],
];

const BASES: [(&str, Base); 4] = [
    ("Hex", Base::Hex),
    ("Dec", Base::Dec),
    ("Oct", Base::Oct),
    ("Bin", Base::Bin),
];
const ANGLES: [(&str, Angle); 3] = [
    ("Degrees", Angle::Degrees),
    ("Radians", Angle::Radians),
    ("Grads", Angle::Grads),
];

impl Calc {
    pub(super) fn scientific(&self, view: &View, cx: &mut Context<Self>) -> AnyElement {
        let bases: Vec<_> = BASES
            .iter()
            .map(|&(label, b)| (label, SetBase(b), view.base == b))
            .collect();
        let angles: Vec<_> = ANGLES
            .iter()
            .map(|&(label, a)| (label, SetAngle(a), view.angle == a))
            .collect();
        let clear = [("⌫", Back, Clear), ("CE", Ce, Clear), ("C", C, Clear)];
        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .flex_1()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(12.))
                    .child(div().flex_1().child(self.segmented(&bases, cx)))
                    .child(div().flex_1().child(self.segmented(&angles, cx))),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(16.))
                    .child(self.check("Inv", Inv, view.inv, cx))
                    .child(self.check("Hyp", Hyp, view.hyp, cx))
                    .child(div().flex_1())
                    .child(self.key_row(&clear, cx).h(px(36.)).w(px(230.))),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .flex_1()
                    .children(GRID.iter().map(|row| {
                        div().flex().flex_row().flex_1().gap(px(16.)).children(
                            row.iter()
                                .map(|group| self.key_row(group, cx).w(px(0.)).flex_grow(group.len() as f32)),
                        )
                    })),
            )
            .into_any_element()
    }

    /// A row of mutually exclusive choices, each a key press.
    pub(super) fn segmented(&self, items: &[(&'static str, Key, bool)], cx: &mut Context<Self>) -> AnyElement {
        let p = &self.palette;
        div()
            .flex()
            .flex_row()
            .gap(px(4.))
            .p(px(4.))
            .rounded(px(10.))
            .bg(p.color("panel"))
            .border_1()
            .border_color(p.color("hairline"))
            .children(items.iter().map(|&(label, key, on)| {
                let enabled = self.calc.enabled(key);
                let segment = div()
                    .id(SharedString::from(format!("seg-{key:?}")))
                    .flex_1()
                    .flex()
                    .items_center()
                    .justify_center()
                    .py(px(5.))
                    .rounded(px(7.))
                    .text_size(px(13.))
                    .child(label);
                if on {
                    segment
                        .bg(p.color("accent"))
                        .text_color(p.color("on_accent"))
                        .into_any_element()
                } else if !enabled {
                    segment.text_color(p.color("text_tertiary")).into_any_element()
                } else {
                    segment
                        .cursor_pointer()
                        .text_color(p.color("text_secondary"))
                        .hover(|s| s.bg(p.color("card_hover")))
                        .on_click(cx.listener(move |this, _, window, cx| this.press(key, window, cx)))
                        .into_any_element()
                }
            }))
            .into_any_element()
    }

    /// A labelled box that is ticked while `on`.
    fn check(&self, label: &'static str, key: Key, on: bool, cx: &mut Context<Self>) -> AnyElement {
        let p = &self.palette;
        let enabled = self.calc.enabled(key);
        let tick = div()
            .size(px(18.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(5.))
            .border_1()
            .border_color(if on { p.color("accent") } else { p.color("hairline") })
            .bg(if on { p.color("accent") } else { p.color("panel") })
            .text_size(px(12.))
            .text_color(p.color("on_accent"))
            .child(if on { "✓" } else { "" });
        let row = div()
            .id(SharedString::from(format!("check-{key:?}")))
            .flex()
            .flex_row()
            .items_center()
            .gap(px(8.))
            .text_size(px(14.))
            .child(tick)
            .child(label);
        if enabled {
            row.cursor_pointer()
                .text_color(p.color("text"))
                .on_click(cx.listener(move |this, _, window, cx| this.press(key, window, cx)))
                .into_any_element()
        } else {
            row.text_color(p.color("text_tertiary")).into_any_element()
        }
    }

    /// The data set while a statistics session is open, with a way to close it.
    pub(super) fn stats_bar(&self, view: &View, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !view.sta {
            return None;
        }
        let p = &self.palette;
        let data = self.calc.stats_data();
        let values = data
            .iter()
            .map(|&x| number::format(x, false, false))
            .collect::<Vec<_>>()
            .join(",  ");
        Some(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.))
                .px(px(12.))
                .py(px(6.))
                .rounded(px(10.))
                .bg(p.color("panel"))
                .border_1()
                .border_color(p.color("hairline"))
                .text_size(px(13.))
                .child(
                    div()
                        .text_color(p.color("accent"))
                        .child(format!("Data ({})", data.len())),
                )
                .child(
                    div()
                        .flex_1()
                        .overflow_hidden()
                        .text_color(p.color("text_secondary"))
                        .child(values),
                )
                .child(
                    div()
                        .id("end-stats")
                        .cursor_pointer()
                        .px(px(8.))
                        .py(px(3.))
                        .rounded(px(6.))
                        .text_color(p.color("text"))
                        .hover(|s| s.bg(p.color("card_hover")))
                        .child("Close")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.calc.end_stats();
                            cx.notify();
                        })),
                )
                .into_any_element(),
        )
    }
}
