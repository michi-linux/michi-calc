//! Scientific mode: XP's key grid, the base and angle selectors, Inv and Hyp, and the statistics strip.

use iced::widget::{Space, button, column, container, row, text};
use iced::{Alignment, Element, Length, Pixels};

use super::keypad::{Def, Kind};
use super::{Calc, Message, boxed};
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
    pub(super) fn scientific(&self, view: &View) -> Element<'static, Message> {
        let bases: Vec<_> = BASES
            .iter()
            .map(|&(label, b)| (label, SetBase(b), view.base == b))
            .collect();
        let angles: Vec<_> = ANGLES
            .iter()
            .map(|&(label, a)| (label, SetAngle(a), view.angle == a))
            .collect();
        let clear = [("⌫", Back, Clear), ("CE", Ce, Clear), ("C", C, Clear)];
        let grid = column(GRID.iter().map(|keys| {
            row(keys.iter().map(|group| {
                self.key_row(group)
                    .width(Length::FillPortion(group.len() as u16))
                    .into()
            }))
            .spacing(16)
            .height(Length::Fill)
            .into()
        }))
        .spacing(6)
        .height(Length::Fill);
        column![
            row![self.segmented(&bases), self.segmented(&angles)].spacing(12),
            row![
                self.check("Inv", Inv, view.inv),
                self.check("Hyp", Hyp, view.hyp),
                Space::new().width(Length::Fill),
                self.key_row(&clear).height(36.).width(230.),
            ]
            .spacing(16)
            .align_y(Alignment::Center),
            grid,
        ]
        .spacing(8)
        .height(Length::Fill)
        .into()
    }

    /// A row of mutually exclusive choices, each a key press.
    pub(super) fn segmented(&self, items: &[(&'static str, Key, bool)]) -> Element<'static, Message> {
        let p = &self.palette;
        let (panel, edge) = (p.color("panel"), p.color("hairline"));
        let (accent, on_accent, soft, hover, dim) = (
            p.color("accent"),
            p.color("on_accent"),
            p.color("text_secondary"),
            p.color("card_hover"),
            p.color("text_tertiary"),
        );
        let segments = items.iter().map(|&(label, key, on)| {
            let enabled = self.calc.enabled(key);
            button(container(text(label).size(13)).center_x(Length::Fill))
                .padding([5, 0])
                .width(Length::Fill)
                .on_press_maybe((enabled && !on).then_some(Message::Press(key)))
                .style(move |_, status| {
                    let (background, text_color) = match (on, status) {
                        (true, _) => (Some(accent), on_accent),
                        (false, button::Status::Hovered | button::Status::Pressed) => (Some(hover), soft),
                        (false, button::Status::Disabled) => (None, dim),
                        (false, button::Status::Active) => (None, soft),
                    };
                    button::Style {
                        background: background.map(Into::into),
                        text_color,
                        border: iced::border::rounded(7),
                        ..button::Style::default()
                    }
                })
                .into()
        });
        container(row(segments).spacing(4))
            .padding(4)
            .width(Length::Fill)
            .style(move |_| boxed(panel, edge, 10.))
            .into()
    }

    /// A labelled box that is ticked while `on`.
    fn check(&self, label: &'static str, key: Key, on: bool) -> Element<'static, Message> {
        let p = &self.palette;
        let enabled = self.calc.enabled(key);
        let (accent, panel, edge, on_accent) = (
            p.color("accent"),
            p.color("panel"),
            p.color("hairline"),
            p.color("on_accent"),
        );
        let (ink, dim) = (p.color("text"), p.color("text_tertiary"));
        let tick = container(text(if on { "✓" } else { "" }).size(12))
            .center(18.)
            .style(move |_| container::Style {
                text_color: Some(on_accent),
                ..boxed(if on { accent } else { panel }, if on { accent } else { edge }, 5.)
            });
        button(
            row![tick, text(label).size(Pixels(14.))]
                .spacing(8)
                .align_y(Alignment::Center),
        )
        .padding(0)
        .on_press_maybe(enabled.then_some(Message::Press(key)))
        .style(move |_, status| button::Style {
            text_color: if status == button::Status::Disabled { dim } else { ink },
            ..button::Style::default()
        })
        .into()
    }

    /// The data set while a statistics session is open, with a way to close it.
    pub(super) fn stats_bar(&self, view: &View) -> Option<Element<'static, Message>> {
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
        let (panel, edge, accent, soft, ink, hover) = (
            p.color("panel"),
            p.color("hairline"),
            p.color("accent"),
            p.color("text_secondary"),
            p.color("text"),
            p.color("card_hover"),
        );
        let close = button(text("Close").size(13))
            .padding([3, 8])
            .on_press(Message::EndStats)
            .style(move |_, status| button::Style {
                background: (status != button::Status::Active).then(|| hover.into()),
                text_color: ink,
                border: iced::border::rounded(6),
                ..button::Style::default()
            });
        Some(
            container(
                row![
                    text(format!("Data ({})", data.len())).size(13).color(accent),
                    container(text(values).size(13).color(soft))
                        .width(Length::Fill)
                        .clip(true),
                    close,
                ]
                .spacing(10)
                .align_y(Alignment::Center),
            )
            .padding([6, 12])
            .style(move |_| boxed(panel, edge, 10.))
            .into(),
        )
    }
}
