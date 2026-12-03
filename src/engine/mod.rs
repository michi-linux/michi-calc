pub mod entry;
pub mod number;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Base {
    Hex,
    Dec,
    Oct,
    Bin,
}

impl Base {
    pub fn radix(self) -> u32 {
        match self {
            Base::Hex => 16,
            Base::Dec => 10,
            Base::Oct => 8,
            Base::Bin => 2,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Standard,
    Scientific,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Angle {
    Degrees,
    Radians,
    Grads,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Func {
    Sin,
    Cos,
    Tan,
    Ln,
    Log,
    XPowY,
    Cube,
    Square,
    Fact,
    Recip,
    Sqrt,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Digit(u8),
    Point,
    Sign,
    Add,
    Sub,
    Mul,
    Div,
    Equals,
    Percent,
    Back,
    Ce,
    C,
    Open,
    Close,
    Fn(Func),
    Pi,
    Exp,
    Fe,
    Dms,
    Mod,
    And,
    Or,
    Xor,
    Lsh,
    Not,
    Int,
    Mc,
    Mr,
    Ms,
    Mplus,
    Sta,
    Ave,
    Sum,
    S,
    Dat,
    Inv,
    Hyp,
    SetBase(Base),
    SetAngle(Angle),
    SetMode(Mode),
}

/// What the UI needs to draw the calculator.
#[derive(Debug, Clone, PartialEq)]
pub struct View {
    pub text: String,
    pub expr: String,
    pub error: Option<&'static str>,
    pub memory: bool,
    pub open_parens: usize,
    pub inv: bool,
    pub hyp: bool,
    pub base: Base,
    pub angle: Angle,
    pub mode: Mode,
    pub sta: bool,
}

pub struct Calculator {
    mode: Mode,
    base: Base,
    angle: Angle,
    inv: bool,
    hyp: bool,
    grouping: bool,
    /// The number being typed; `None` once the display shows a computed value.
    entry: Option<String>,
    cur: f64,
}

impl Calculator {
    pub fn new() -> Self {
        Calculator {
            mode: Mode::Standard,
            base: Base::Dec,
            angle: Angle::Degrees,
            inv: false,
            hyp: false,
            grouping: true,
            entry: None,
            cur: 0.0,
        }
    }

    pub fn set_grouping(&mut self, on: bool) {
        self.grouping = on;
    }

    pub fn press(&mut self, key: Key) {
        match key {
            Key::Digit(d) => {
                let base = self.base;
                entry::push_digit(self.typing(), d, base);
                self.sync();
            }
            Key::Point => {
                let base = self.base;
                entry::push_point(self.typing(), base);
                self.sync();
            }
            Key::Sign => match self.entry.as_mut() {
                Some(text) => {
                    entry::toggle_sign(text);
                    self.sync();
                }
                None => self.cur = -self.cur,
            },
            Key::Back => {
                if let Some(text) = self.entry.as_mut() {
                    entry::back(text);
                    self.sync();
                }
            }
            Key::Ce => {
                self.entry = Some("0".into());
                self.sync();
            }
            Key::C => {
                let (mode, base, angle, grouping) = (self.mode, self.base, self.angle, self.grouping);
                *self = Calculator::new();
                (self.mode, self.base, self.angle, self.grouping) = (mode, base, angle, grouping);
            }
            _ => {}
        }
    }

    /// The buffer for the number being typed, starting a new one when the display shows a result.
    fn typing(&mut self) -> &mut String {
        self.entry.get_or_insert_with(|| "0".into())
    }

    /// Keeps `cur` equal to what is typed.
    fn sync(&mut self) {
        if let Some(text) = &self.entry {
            self.cur = entry::parse(text);
        }
    }

    pub fn view(&self) -> View {
        let text = match &self.entry {
            Some(text) => entry::show(text, self.grouping),
            None => number::format(self.cur, self.grouping, false),
        };
        View {
            text,
            expr: String::new(),
            error: None,
            memory: false,
            open_parens: 0,
            inv: self.inv,
            hyp: self.hyp,
            base: self.base,
            angle: self.angle,
            mode: self.mode,
            sta: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Key::*;

    fn run(keys: &[Key]) -> String {
        let mut c = Calculator::new();
        for k in keys {
            c.press(*k);
        }
        c.view().text
    }

    #[test]
    fn digits_append() {
        assert_eq!(run(&[Digit(7), Digit(8)]), "78");
    }

    #[test]
    fn point_makes_a_fraction() {
        assert_eq!(run(&[Digit(1), Point, Digit(5)]), "1.5");
    }

    #[test]
    fn a_second_point_is_ignored() {
        assert_eq!(run(&[Digit(1), Point, Point, Digit(5)]), "1.5");
    }

    #[test]
    fn leading_zeros_collapse() {
        assert_eq!(run(&[Digit(0), Digit(0), Digit(7)]), "7");
    }

    #[test]
    fn sign_toggles() {
        assert_eq!(run(&[Digit(7), Sign]), "-7");
        assert_eq!(run(&[Digit(7), Sign, Sign]), "7");
    }

    #[test]
    fn back_removes_the_last_digit() {
        assert_eq!(run(&[Digit(7), Digit(8), Back]), "7");
    }

    #[test]
    fn back_on_one_digit_gives_zero() {
        assert_eq!(run(&[Digit(7), Back]), "0");
    }

    #[test]
    fn ce_clears_the_entry() {
        assert_eq!(run(&[Digit(5), Digit(7), Ce]), "0");
    }

    #[test]
    fn c_clears_everything() {
        assert_eq!(run(&[Digit(5), C]), "0");
    }

    #[test]
    fn hex_digits_are_ignored_in_decimal() {
        assert_eq!(run(&[Digit(1), Digit(10)]), "1");
    }

    #[test]
    fn typed_digits_are_grouped_and_grouping_can_be_turned_off() {
        assert_eq!(run(&[Digit(1), Digit(2), Digit(3), Digit(4)]), "1,234");
        let mut c = Calculator::new();
        c.set_grouping(false);
        for d in [1, 2, 3, 4] {
            c.press(Digit(d));
        }
        assert_eq!(c.view().text, "1234");
    }

    #[test]
    fn a_fresh_calculator_shows_zero() {
        assert_eq!(run(&[]), "0");
    }
}
