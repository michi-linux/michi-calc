//! Binary operators and the errors the engine reports.

pub const DIV_ZERO: &str = "Cannot divide by zero";
pub const INVALID: &str = "Invalid input for function";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bin {
    Add,
    Sub,
    Mul,
    Div,
}

impl Bin {
    pub fn symbol(self) -> &'static str {
        match self {
            Bin::Add => "+",
            Bin::Sub => "-",
            Bin::Mul => "×",
            Bin::Div => "÷",
        }
    }

    /// `a op b`, or the message to show when the result is not a number.
    pub fn apply(self, a: f64, b: f64) -> Result<f64, &'static str> {
        let r = match self {
            Bin::Add => a + b,
            Bin::Sub => a - b,
            Bin::Mul => a * b,
            Bin::Div if b == 0.0 => return Err(DIV_ZERO),
            Bin::Div => a / b,
        };
        if r.is_finite() { Ok(r) } else { Err(INVALID) }
    }
}
