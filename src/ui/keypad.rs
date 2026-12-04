//! The keys: what each one is called, what it presses and how it looks.

use iced::font::Weight;
use iced::widget::{button, column, container, row, text};
use iced::{Element, Length, Pixels};

use super::assets::{self, Icon};
use super::{Calc, Message, boxed, over, weight};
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
    pub(super) fn keypad(&self, view: &View) -> Element<'static, Message> {
        match view.mode {
            Mode::Standard => self.standard(view),
            Mode::Scientific => self.scientific(view),
        }
    }

    /// XP's Standard layout: the memory keys in a column on the left under the memory indicator, and beside them
    /// Backspace, CE and C over the five-column grid of digits and operators.
    fn standard(&self, view: &View) -> Element<'static, Message> {
        let p = &self.palette;
        let (panel, edge, accent) = (p.color("panel"), p.color("hairline"), p.color("accent"));
        let indicator = container(
            text(if view.memory { "M" } else { "" })
                .size(22)
                .font(weight(Weight::Semibold)),
        )
        .center(Length::Fill)
        .style(move |_| container::Style {
            text_color: Some(accent),
            ..boxed(panel, edge, 8.)
        });
        let line = |side: Element<'static, Message>, keys: Element<'static, Message>| {
            row![container(side).width(64.), keys].spacing(6).height(Length::Fill)
        };
        let mut pad = column![line(indicator.into(), self.key_row(CLEAR).width(Length::Fill).into())]
            .spacing(6)
            .height(Length::Fill);
        for (&(label, key, kind), keys) in MEMORY.iter().zip(STANDARD) {
            pad = pad.push(line(
                self.key(label, key, kind),
                self.key_row(keys).width(Length::Fill).into(),
            ));
        }
        pad.into()
    }

    /// The keys side by side, sharing the width; the caller sets the height.
    pub(super) fn key_row(&self, keys: &[Def]) -> iced::widget::Row<'static, Message> {
        row(keys.iter().map(|&(label, key, kind)| self.key(label, key, kind)))
            .spacing(6)
            .height(Length::Fill)
    }

    fn key(&self, label: &'static str, key: Key, kind: Kind) -> Element<'static, Message> {
        let p = &self.palette;
        let enabled = self.calc.enabled(key);
        let (fill, ink) = match kind {
            Primary => (p.color("accent"), p.color("on_accent")),
            Operator => (p.color("card"), p.color("accent")),
            Function | Memory | Clear => (p.color("panel"), p.color("text_secondary")),
            Number => (p.color("card"), p.color("text")),
        };
        let (panel, hover, pressed, dim) = (
            p.color("panel"),
            p.color("card_hover"),
            p.color("hairline"),
            p.color("text_tertiary"),
        );
        // Backspace and 1/x are icons; every other key is its label.
        let scientific = self.calc.view().mode == Mode::Scientific;
        let shown = over(if enabled { ink } else { dim }, if enabled { fill } else { panel });
        let glyph: Element<'static, Message> = match key {
            Back => assets::icon(Icon::Backspace, if scientific { 28. } else { 34. }, shown),
            Fn(Func::Recip) => assets::icon(Icon::Inverse, 28., shown),
            _ => text(label).size(Pixels(if kind == Memory { 13. } else { 18. })).into(),
        };
        button(container(glyph).center(Length::Fill))
            .padding(0)
            .width(Length::Fill)
            .height(Length::Fill)
            .on_press_maybe(enabled.then_some(Message::Press(key)))
            .style(move |_, status| {
                let (background, text_color) = match status {
                    button::Status::Active => (fill, ink),
                    button::Status::Hovered => (hover, ink),
                    button::Status::Pressed => (pressed, ink),
                    button::Status::Disabled => (panel, dim),
                };
                button::Style {
                    background: Some(background.into()),
                    text_color,
                    border: iced::border::rounded(8),
                    ..button::Style::default()
                }
            })
            .into()
    }
}
