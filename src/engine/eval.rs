//! Binary operators and the errors the engine reports.

use super::Mode;

pub const DIV_ZERO: &str = "Cannot divide by zero";
pub const INVALID: &str = "Invalid input for function";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bin {
    Add,
    Sub,
    Mul,
    Div,
    Pow,
    Root,
}

impl Bin {
    pub fn symbol(self) -> &'static str {
        match self {
            Bin::Add => "+",
            Bin::Sub => "-",
            Bin::Mul => "×",
            Bin::Div => "÷",
            Bin::Pow => "^",
            Bin::Root => "root",
        }
    }

    /// Binding strength; Standard mode treats every operator alike so it chains left to right.
    pub fn prec(self, mode: Mode) -> u8 {
        match (mode, self) {
            (Mode::Standard, _) => 0,
            (_, Bin::Add | Bin::Sub) => 1,
            (_, Bin::Mul | Bin::Div) => 2,
            (_, Bin::Pow | Bin::Root) => 3,
        }
    }

    pub fn right_assoc(self, mode: Mode) -> bool {
        mode == Mode::Scientific && matches!(self, Bin::Pow | Bin::Root)
    }

    /// `a op b`, or the message to show when the result is not a number.
    pub fn apply(self, a: f64, b: f64) -> Result<f64, &'static str> {
        let r = match self {
            Bin::Add => a + b,
            Bin::Sub => a - b,
            Bin::Mul => a * b,
            Bin::Div if b == 0.0 => return Err(DIV_ZERO),
            Bin::Div => a / b,
            Bin::Pow => a.powf(b),
            Bin::Root if b == 0.0 => return Err(INVALID),
            Bin::Root => a.powf(1.0 / b),
        };
        if r.is_finite() { Ok(r) } else { Err(INVALID) }
    }
}
