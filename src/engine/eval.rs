//! Binary operators and the errors the engine reports.

use super::number::Num;
use super::{Base, Mode};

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
    Mod,
    And,
    Or,
    Xor,
    Lsh,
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
            Bin::Mod => "Mod",
            Bin::And => "And",
            Bin::Or => "Or",
            Bin::Xor => "Xor",
            Bin::Lsh => "Lsh",
        }
    }

    /// Binding strength; Standard mode treats every operator alike so it chains left to right.
    pub fn prec(self, mode: Mode) -> u8 {
        match (mode, self) {
            (Mode::Standard, _) => 0,
            (_, Bin::Or | Bin::Xor) => 1,
            (_, Bin::And) => 2,
            (_, Bin::Lsh) => 3,
            (_, Bin::Add | Bin::Sub) => 4,
            (_, Bin::Mul | Bin::Div | Bin::Mod) => 5,
            (_, Bin::Pow | Bin::Root) => 6,
        }
    }

    pub fn right_assoc(self, mode: Mode) -> bool {
        mode == Mode::Scientific && matches!(self, Bin::Pow | Bin::Root)
    }

    /// `a op b`, or the message to show when the result is not a number. Decimal arithmetic is in `f64`; the
    /// logic operators and every non-decimal base work on the 64-bit integers.
    pub fn apply(self, a: Num, b: Num, base: Base) -> Result<Num, &'static str> {
        if base == Base::Dec {
            let r = match self {
                Bin::Add => Some(a.f + b.f),
                Bin::Sub => Some(a.f - b.f),
                Bin::Mul => Some(a.f * b.f),
                Bin::Div if b.f == 0.0 => return Err(DIV_ZERO),
                Bin::Div => Some(a.f / b.f),
                Bin::Pow => Some(a.f.powf(b.f)),
                Bin::Root if b.f == 0.0 => return Err(INVALID),
                Bin::Root => Some(a.f.powf(1.0 / b.f)),
                _ => None,
            };
            if let Some(r) = r {
                return if r.is_finite() {
                    Ok(Num::from_f(r))
                } else {
                    Err(INVALID)
                };
            }
        }
        let (x, y) = (a.i, b.i);
        let r = match self {
            Bin::Add => x.wrapping_add(y),
            Bin::Sub => x.wrapping_sub(y),
            Bin::Mul => x.wrapping_mul(y),
            Bin::Div | Bin::Mod if y == 0 => return Err(DIV_ZERO),
            Bin::Div => x.wrapping_div(y),
            Bin::Mod => x.wrapping_rem(y),
            Bin::And => x & y,
            Bin::Or => x | y,
            Bin::Xor => x ^ y,
            Bin::Lsh if (0..64).contains(&y) => ((x as u64) << y) as i64,
            Bin::Lsh => 0,
            Bin::Pow => match u32::try_from(y).ok().and_then(|e| x.checked_pow(e)) {
                Some(r) => r,
                None => return Err(INVALID),
            },
            Bin::Root => return Err(INVALID),
        };
        Ok(Num::from_i(r))
    }
}
