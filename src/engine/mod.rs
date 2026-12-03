pub mod entry;
pub mod eval;
pub mod funcs;
pub mod number;
pub mod stats;

use eval::{Bin, DIV_ZERO, INVALID};
use number::Num;
use stats::Stats;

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Standard,
    Scientific,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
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

/// Pending work on the expression stack: an operator waiting for its right operand, or an open parenthesis.
#[derive(Debug, Clone, Copy)]
enum Sym {
    Bin(Bin),
    Open,
}

pub struct Calculator {
    mode: Mode,
    base: Base,
    angle: Angle,
    inv: bool,
    hyp: bool,
    fe: bool,
    grouping: bool,
    /// The number being typed; `None` once the display shows a computed value.
    entry: Option<String>,
    /// The value the display stands for; operators and `=` take their operand from here.
    cur: Num,
    /// The memory register, shared by both modes and untouched by C.
    memory: Num,
    /// The statistics data set, present from Sta until the session ends.
    stats: Option<Stats>,
    vals: Vec<Num>,
    ops: Vec<Sym>,
    /// The last operator and its right operand, which `=` repeats.
    last: Option<(Bin, Num)>,
    /// True right after an operator was pressed, so the next operator replaces it.
    after_op: bool,
    expr: Vec<String>,
    /// True right after `)`, whose group is already in `expr`.
    closed: bool,
    error: Option<&'static str>,
}

impl Calculator {
    pub fn new() -> Self {
        Calculator {
            mode: Mode::Standard,
            base: Base::Dec,
            angle: Angle::Degrees,
            inv: false,
            hyp: false,
            fe: false,
            grouping: true,
            entry: None,
            cur: Num::ZERO,
            memory: Num::ZERO,
            stats: None,
            vals: Vec::new(),
            ops: Vec::new(),
            last: None,
            after_op: false,
            expr: Vec::new(),
            closed: false,
            error: None,
        }
    }

    /// Whether `key` does anything right now; the UI dims the keys that are not.
    pub fn enabled(&self, key: Key) -> bool {
        let dec = self.base == Base::Dec;
        let scientific = self.mode == Mode::Scientific;
        match key {
            Key::Digit(d) => u32::from(d) < self.base.radix(),
            // Standard's own keys that need a decimal value; Hex, Oct and Bin are integers only.
            Key::Point | Key::Percent | Key::Fn(Func::Sqrt | Func::Recip) => dec,
            // Scientific's keys that need a decimal value.
            Key::Exp | Key::Pi | Key::Dms | Key::Fe | Key::Fn(_) | Key::Inv | Key::Hyp | Key::SetAngle(_) => {
                dec && scientific
            }
            Key::Sta => dec && scientific,
            Key::Ave | Key::Sum | Key::S | Key::Dat => dec && self.stats.is_some(),
            Key::SetBase(_)
            | Key::Open
            | Key::Close
            | Key::Mod
            | Key::And
            | Key::Or
            | Key::Xor
            | Key::Lsh
            | Key::Not
            | Key::Int => scientific,
            _ => true,
        }
    }

    /// The display as plain text: no grouping, the typed digits as typed.
    pub fn copy_text(&self) -> String {
        if let Some(message) = self.error {
            return message.into();
        }
        match (&self.entry, self.base) {
            (Some(text), _) => text.clone(),
            (None, Base::Dec) => number::format(self.cur.f, false, self.fe),
            (None, base) => number::format_int(self.cur.i, base),
        }
    }

    /// Takes `text` as the display value; `false` (and nothing changes) when it is not a number.
    pub fn paste(&mut self, text: &str) -> bool {
        let Some(value) = number::parse_text(text, self.base) else {
            return false;
        };
        if self.error.is_some() {
            self.clear();
        }
        self.cur = value;
        self.settle();
        true
    }

    /// The values entered with Dat, for the statistics panel.
    pub fn stats_data(&self) -> &[f64] {
        self.stats.as_ref().map_or(&[], Stats::data)
    }

    /// Closes the statistics session and forgets its data.
    pub fn end_stats(&mut self) {
        self.stats = None;
    }

    /// Chooses the angle unit without a key press, so it can be set before the mode allows the key.
    pub fn set_angle(&mut self, angle: Angle) {
        self.angle = angle;
    }

    pub fn set_grouping(&mut self, on: bool) {
        self.grouping = on;
    }

    pub fn press(&mut self, key: Key) {
        if self.error.is_some() {
            self.clear();
            // The next digit starts over, and the selectors apply as usual; any other key only clears the error.
            if !matches!(
                key,
                Key::Digit(_) | Key::SetMode(_) | Key::SetBase(_) | Key::SetAngle(_)
            ) {
                return;
            }
        }
        if !self.enabled(key) {
            return;
        }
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
            Key::Sign if self.base != Base::Dec => {
                self.cur = Num::from_i(self.cur.i.wrapping_neg());
                self.settle();
            }
            Key::Sign => match self.entry.as_mut() {
                Some(text) => {
                    entry::toggle_sign(text);
                    self.sync();
                }
                None => {
                    self.cur = Num::from_f(-self.cur.f);
                    self.after_op = false;
                }
            },
            Key::Back => {
                if let Some(text) = self.entry.as_mut() {
                    entry::back(text);
                    self.sync();
                }
            }
            Key::Ce => {
                self.entry = Some("0".into());
                self.after_op = false;
                self.sync();
            }
            Key::C => self.clear(),
            Key::Add => self.binary(Bin::Add),
            Key::Sub => self.binary(Bin::Sub),
            Key::Mul => self.binary(Bin::Mul),
            Key::Div => self.binary(Bin::Div),
            Key::Mod => self.binary(Bin::Mod),
            Key::And => self.binary(Bin::And),
            Key::Or => self.binary(Bin::Or),
            Key::Xor => self.binary(Bin::Xor),
            Key::Lsh => self.binary(Bin::Lsh),
            Key::Sta => {
                self.stats.get_or_insert_with(Stats::default);
            }
            Key::Dat => {
                if let Some(stats) = &mut self.stats {
                    stats.add(self.cur.f);
                }
                self.settle();
            }
            Key::Ave | Key::Sum | Key::S => {
                let Some(stats) = &self.stats else { return };
                let result = match (key, self.inv) {
                    (Key::Ave, false) => stats.mean(),
                    (Key::Ave, true) => stats.mean_sq(),
                    (Key::Sum, false) => Some(stats.sum()),
                    (Key::Sum, true) => Some(stats.sum_sq()),
                    (_, false) => stats.std_sample(),
                    (_, true) => stats.std_pop(),
                };
                match result.filter(|v| v.is_finite()) {
                    Some(v) => {
                        self.cur = Num::from_f(v);
                        self.settle();
                        self.reset_modifiers();
                    }
                    None => self.fail(INVALID),
                }
            }
            Key::Mc => self.memory = Num::ZERO,
            Key::Ms => {
                self.memory = self.cur;
                self.settle();
            }
            Key::Mr => {
                self.cur = match self.base {
                    Base::Dec => self.memory,
                    _ => Num::from_i(self.memory.i),
                };
                self.settle();
            }
            Key::Mplus => match Bin::Add.apply(self.memory, self.cur, self.base) {
                Ok(sum) => {
                    self.memory = sum;
                    self.settle();
                }
                Err(message) => self.fail(message),
            },
            Key::Not => {
                self.cur = Num::from_i(!self.cur.i);
                self.settle();
            }
            Key::SetBase(base) => self.set_base(base),
            Key::Inv => self.inv = !self.inv,
            Key::Hyp => self.hyp = !self.hyp,
            Key::SetAngle(angle) => self.angle = angle,
            Key::Exp => {
                let base = self.base;
                entry::push_exp(self.typing(), base);
                self.sync();
            }
            Key::Fe => {
                self.fe = !self.fe;
                self.settle();
            }
            Key::Pi => {
                self.cur = Num::from_f(if self.inv {
                    std::f64::consts::TAU
                } else {
                    std::f64::consts::PI
                });
                self.settle();
                self.reset_modifiers();
            }
            Key::Dms => {
                self.cur = Num::from_f(funcs::dms(self.cur.f, self.inv));
                self.settle();
                self.reset_modifiers();
            }
            Key::Int => {
                self.cur = Num::from_f(self.cur.f.trunc());
                self.settle();
            }
            Key::Fn(Func::XPowY) => {
                let op = if self.inv { Bin::Root } else { Bin::Pow };
                self.reset_modifiers();
                self.binary(op);
            }
            Key::Open => self.open(),
            Key::Close => self.close(),
            Key::SetMode(mode) => {
                if mode == Mode::Standard {
                    self.set_base(Base::Dec);
                    self.end_stats();
                }
                self.mode = mode;
                if !self.ops.is_empty() {
                    self.clear();
                }
            }
            Key::Equals => self.equals(),
            Key::Percent => {
                let share = self.vals.last().map_or(0.0, |a| a.f * self.cur.f / 100.0);
                if share.is_finite() {
                    self.cur = Num::from_f(share);
                    self.settle();
                } else {
                    self.fail(INVALID);
                }
            }
            Key::Fn(Func::Recip) if self.cur.f == 0.0 => self.fail(DIV_ZERO),
            Key::Fn(f) => match funcs::apply(f, self.cur.f, self.inv, self.hyp, self.angle) {
                Some(v) => {
                    self.cur = Num::from_f(v);
                    self.settle();
                    self.reset_modifiers();
                }
                None => self.fail(INVALID),
            },
        }
    }

    /// Forgets the calculation in progress; settings stay.
    fn clear(&mut self) {
        self.entry = None;
        self.cur = Num::ZERO;
        self.vals.clear();
        self.ops.clear();
        self.last = None;
        self.after_op = false;
        self.closed = false;
        self.inv = false;
        self.hyp = false;
        self.expr.clear();
        self.error = None;
    }

    /// Inv and Hyp apply to one function, then switch themselves off.
    fn reset_modifiers(&mut self) {
        self.inv = false;
        self.hyp = false;
    }

    fn fail(&mut self, message: &'static str) {
        self.clear();
        self.error = Some(message);
    }

    /// The display now shows a computed value, not something being typed.
    fn settle(&mut self) {
        self.entry = None;
        self.after_op = false;
        self.closed = false;
    }

    /// The buffer for the number being typed, starting a new one when the display shows a result.
    fn typing(&mut self) -> &mut String {
        self.after_op = false;
        self.closed = false;
        self.entry.get_or_insert_with(|| "0".into())
    }

    /// Keeps `cur` equal to what is typed.
    fn sync(&mut self) {
        if let Some(text) = &self.entry {
            self.cur = match self.base {
                Base::Dec => Num::from_f(entry::parse(text)),
                base => Num::from_i(entry::parse_int(text, base)),
            };
        }
    }

    fn show(&self, value: Num) -> String {
        match self.base {
            Base::Dec => number::format(value.f, self.grouping, self.fe),
            base => number::format_int(value.i, base),
        }
    }

    /// Re-reads the value in another base; going to a non-decimal base drops the fraction.
    fn set_base(&mut self, base: Base) {
        if self.entry.is_some() {
            self.settle();
        }
        self.base = base;
        if base != Base::Dec {
            self.cur = Num::from_i(self.cur.i);
            for v in &mut self.vals {
                *v = Num::from_i(v.i);
            }
            if let Some((_, rhs)) = &mut self.last {
                *rhs = Num::from_i(rhs.i);
            }
        }
        self.reset_modifiers();
    }

    /// Pops the top operator and folds it with its two operands.
    fn reduce(&mut self) -> Result<(), &'static str> {
        let Some(Sym::Bin(op)) = self.ops.pop() else {
            return Ok(());
        };
        let b = self.vals.pop().expect("right operand");
        let a = self.vals.pop().expect("left operand");
        self.vals.push(op.apply(a, b, self.base)?);
        self.last = Some((op, b));
        Ok(())
    }

    fn binary(&mut self, op: Bin) {
        if self.after_op {
            if let Some(Sym::Bin(top)) = self.ops.last_mut() {
                *top = op;
                self.expr.pop();
                self.expr.push(op.symbol().into());
            }
            return;
        }
        if !std::mem::take(&mut self.closed) {
            self.expr.push(self.show(self.cur));
        }
        self.vals.push(self.cur);
        let mode = self.mode;
        while let Some(&Sym::Bin(top)) = self.ops.last() {
            let (held, new) = (top.prec(mode), op.prec(mode));
            if held < new || (held == new && op.right_assoc(mode)) {
                break;
            }
            if let Err(message) = self.reduce() {
                return self.fail(message);
            }
        }
        self.ops.push(Sym::Bin(op));
        self.expr.push(op.symbol().into());
        self.cur = *self.vals.last().expect("operand");
        self.entry = None;
        self.after_op = true;
    }

    fn open(&mut self) {
        if self.mode == Mode::Scientific && (self.after_op || self.ops.is_empty()) {
            self.ops.push(Sym::Open);
            self.expr.push("(".into());
            self.entry = None;
            self.after_op = true;
        }
    }

    fn close(&mut self) {
        if !self.ops.iter().any(|s| matches!(s, Sym::Open)) {
            return;
        }
        self.expr.push(self.show(self.cur));
        self.vals.push(self.cur);
        while matches!(self.ops.last(), Some(Sym::Bin(_))) {
            if let Err(message) = self.reduce() {
                return self.fail(message);
            }
        }
        self.ops.pop();
        if self.ops.is_empty() {
            // The group is the whole result; `=` must not repeat the operation that was inside it.
            self.last = None;
        }
        self.cur = self.vals.pop().expect("group value");
        self.expr.push(")".into());
        self.settle();
        self.closed = true;
    }

    fn equals(&mut self) {
        if self.ops.is_empty() {
            if let Some((op, rhs)) = self.last {
                match op.apply(self.cur, rhs, self.base) {
                    Ok(v) => self.cur = v,
                    Err(message) => return self.fail(message),
                }
            }
        } else {
            self.vals.push(self.cur);
            while !self.ops.is_empty() {
                if let Err(message) = self.reduce() {
                    return self.fail(message);
                }
            }
            self.cur = self.vals.pop().expect("result");
            self.vals.clear();
        }
        self.expr.clear();
        self.settle();
    }

    pub fn view(&self) -> View {
        let text = match &self.entry {
            Some(text) => entry::show(text, self.grouping && self.base == Base::Dec),
            None => self.show(self.cur),
        };
        View {
            text,
            expr: self.expr.join(" "),
            error: self.error,
            memory: self.memory.f != 0.0 || self.memory.i != 0,
            open_parens: self.ops.iter().filter(|s| matches!(s, Sym::Open)).count(),
            inv: self.inv,
            hyp: self.hyp,
            base: self.base,
            angle: self.angle,
            mode: self.mode,
            sta: self.stats.is_some(),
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

    fn view_after(keys: &[Key]) -> View {
        let mut c = Calculator::new();
        for k in keys {
            c.press(*k);
        }
        c.view()
    }

    #[test]
    fn standard_chains_left_to_right() {
        assert_eq!(run(&[Digit(2), Add, Digit(3), Mul, Digit(4), Equals]), "20");
    }

    #[test]
    fn float_noise_does_not_reach_the_display() {
        assert_eq!(
            run(&[Digit(0), Point, Digit(1), Add, Digit(0), Point, Digit(2), Equals]),
            "0.3"
        );
    }

    #[test]
    fn the_last_operator_pressed_wins() {
        assert_eq!(run(&[Digit(5), Add, Mul, Digit(3), Equals]), "15");
    }

    #[test]
    fn equals_without_an_operand_reuses_the_display() {
        assert_eq!(run(&[Digit(5), Add, Equals]), "10");
    }

    #[test]
    fn equals_repeats_the_last_operation() {
        assert_eq!(run(&[Digit(5), Add, Digit(3), Equals, Equals]), "11");
    }

    #[test]
    fn percent_is_a_share_of_the_first_operand() {
        let keys = [Digit(2), Digit(0), Digit(0), Add, Digit(1), Digit(0), Percent];
        assert_eq!(run(&keys), "20");
        assert_eq!(run(&[&keys[..], &[Equals]].concat()), "220");
    }

    #[test]
    fn sqrt_and_reciprocal_act_on_the_display() {
        assert_eq!(run(&[Digit(9), Fn(Func::Sqrt)]), "3");
        assert_eq!(run(&[Digit(4), Fn(Func::Recip)]), "0.25");
    }

    #[test]
    fn dividing_by_zero_is_an_error() {
        let v = view_after(&[Digit(1), Div, Digit(0), Equals]);
        assert_eq!(v.error, Some("Cannot divide by zero"));
        assert_eq!(
            view_after(&[Digit(0), Fn(Func::Recip)]).error,
            Some("Cannot divide by zero")
        );
    }

    #[test]
    fn sqrt_of_a_negative_is_an_error() {
        let v = view_after(&[Digit(1), Sign, Fn(Func::Sqrt)]);
        assert_eq!(v.error, Some("Invalid input for function"));
    }

    #[test]
    fn an_error_clears_on_the_next_key() {
        let v = view_after(&[Digit(1), Div, Digit(0), Equals, Digit(7)]);
        assert_eq!((v.error, v.text.as_str()), (None, "7"));
    }

    #[test]
    fn overflow_is_an_error_not_inf() {
        let mut c = Calculator::new();
        for k in [[Digit(9); 32].as_slice(), &[Mul], &[Digit(9); 32]].concat() {
            c.press(k);
        }
        // Each `=` multiplies by 1e32 again, so this overflows an f64 within a dozen presses.
        let mut error = None;
        for _ in 0..12 {
            c.press(Equals);
            error = error.or(c.view().error);
            if error.is_some() {
                break;
            }
            assert!(!c.view().text.contains("inf") && !c.view().text.contains("NaN"));
        }
        assert_eq!(error, Some("Invalid input for function"));
    }

    #[test]
    fn backspace_after_a_result_does_nothing() {
        assert_eq!(run(&[Digit(2), Add, Digit(3), Equals, Back]), "5");
    }

    #[test]
    fn the_pending_expression_is_shown() {
        assert_eq!(view_after(&[Digit(5), Add]).expr, "5 +");
        assert_eq!(view_after(&[Digit(5), Add, Digit(3), Equals]).expr, "");
    }

    fn sci(keys: &[Key]) -> View {
        let mut c = Calculator::new();
        c.press(SetMode(Mode::Scientific));
        for k in keys {
            c.press(*k);
        }
        c.view()
    }

    #[test]
    fn scientific_honours_operator_precedence() {
        assert_eq!(sci(&[Digit(2), Add, Digit(3), Mul, Digit(4), Equals]).text, "14");
        assert_eq!(sci(&[Digit(2), Mul, Digit(3), Add, Digit(4), Equals]).text, "10");
    }

    #[test]
    fn power_binds_tighter_than_multiplication_and_is_right_associative() {
        assert_eq!(
            sci(&[Digit(2), Mul, Digit(3), Fn(Func::XPowY), Digit(2), Equals]).text,
            "18"
        );
        assert_eq!(
            sci(&[Digit(2), Fn(Func::XPowY), Digit(3), Fn(Func::XPowY), Digit(2), Equals]).text,
            "512"
        );
    }

    #[test]
    fn parentheses_group() {
        // Ignoring the parentheses would chain to 18; precedence alone would give 12.
        let keys = [
            Digit(4),
            Add,
            Open,
            Digit(2),
            Add,
            Digit(3),
            Close,
            Mul,
            Digit(2),
            Equals,
        ];
        assert_eq!(sci(&keys).text, "14");
    }

    #[test]
    fn open_parentheses_are_counted() {
        assert_eq!(sci(&[Open, Open, Digit(1)]).open_parens, 2);
        assert_eq!(sci(&[Open, Open, Digit(1), Close]).open_parens, 1);
    }

    #[test]
    fn close_without_open_is_ignored() {
        assert_eq!(sci(&[Digit(5), Close]).text, "5");
    }

    #[test]
    fn equals_closes_open_parentheses() {
        let keys = [Digit(2), Mul, Open, Digit(3), Add, Digit(4), Equals];
        assert_eq!(sci(&keys).text, "14");
        assert_eq!(sci(&keys).open_parens, 0);
    }

    #[test]
    fn standard_ignores_parentheses() {
        assert_eq!(view_after(&[Open, Digit(5)]).open_parens, 0);
    }

    #[test]
    fn switching_mode_keeps_a_lone_value_and_drops_a_pending_expression() {
        let mut c = Calculator::new();
        c.press(Digit(5));
        c.press(SetMode(Mode::Scientific));
        assert_eq!(c.view().text, "5");
        c.press(Add);
        c.press(SetMode(Mode::Standard));
        assert_eq!((c.view().text.as_str(), c.view().expr.as_str()), ("0", ""));
    }

    #[test]
    fn sine_key_uses_degrees_by_default_and_errors_on_a_bad_input() {
        assert_eq!(sci(&[Digit(9), Digit(0), Fn(Func::Sin)]).text, "1");
        assert_eq!(sci(&[Digit(0), Fn(Func::Ln)]).error, Some("Invalid input for function"));
        assert_eq!(
            sci(&[Digit(1), Sign, Fn(Func::Fact)]).error,
            Some("Invalid input for function")
        );
    }

    #[test]
    fn inv_and_hyp_toggle_and_reset_after_one_function() {
        let v = sci(&[Inv, Hyp]);
        assert!((v.inv, v.hyp) == (true, true));
        let v = sci(&[Inv, Hyp, Digit(1), Fn(Func::Sin)]);
        assert!((v.inv, v.hyp) == (false, false));
        let v = sci(&[Inv, Inv]);
        assert!(!v.inv);
    }

    #[test]
    fn inv_power_is_the_root() {
        assert_eq!(sci(&[Digit(8), Inv, Fn(Func::XPowY), Digit(3), Equals]).text, "2");
    }

    #[test]
    fn pi_and_its_inverse() {
        assert_eq!(sci(&[Pi]).text, "3.14159265358979");
        assert_eq!(sci(&[Inv, Pi]).text, "6.28318530717959");
    }

    #[test]
    fn exp_enters_an_exponent() {
        assert_eq!(sci(&[Digit(1), Exp, Digit(2)]).text, "1e+2");
        assert_eq!(sci(&[Digit(1), Exp, Digit(2), Equals]).text, "100");
        assert_eq!(sci(&[Digit(1), Exp, Sign, Digit(2), Equals]).text, "0.01");
    }

    #[test]
    fn fe_toggles_exponent_display() {
        let keys = [Digit(1), Digit(2), Digit(3), Digit(4), Digit(5)];
        assert_eq!(sci(&[&keys[..], &[Fe]].concat()).text, "1.2345e+4");
        assert_eq!(sci(&[&keys[..], &[Fe, Fe]].concat()).text, "12,345");
    }

    #[test]
    fn dms_converts_between_degrees_and_degrees_minutes_seconds() {
        assert_eq!(sci(&[Digit(1), Point, Digit(5), Dms]).text, "1.3");
        assert_eq!(sci(&[Digit(1), Point, Digit(3), Inv, Dms]).text, "1.5");
    }

    #[test]
    fn int_truncates_toward_zero() {
        assert_eq!(sci(&[Digit(3), Point, Digit(7), Int]).text, "3");
        assert_eq!(sci(&[Digit(3), Point, Digit(7), Sign, Int]).text, "-3");
    }

    #[test]
    fn the_angle_unit_can_be_chosen() {
        let v = sci(&[SetAngle(Angle::Grads)]);
        assert_eq!(v.angle, Angle::Grads);
        assert_eq!(
            sci(&[SetAngle(Angle::Grads), Digit(1), Digit(0), Digit(0), Fn(Func::Sin)]).text,
            "1"
        );
    }

    fn hex(keys: &[Key]) -> View {
        sci(&[&[SetBase(Base::Hex)][..], keys].concat())
    }

    fn f() -> Key {
        Digit(15)
    }

    #[test]
    fn hex_arithmetic() {
        assert_eq!(hex(&[f(), f(), Add, Digit(1), Equals]).text, "100");
    }

    #[test]
    fn digits_are_enabled_per_base() {
        let mut c = Calculator::new();
        c.press(SetMode(Mode::Scientific));
        assert!(!c.enabled(Digit(10)));
        c.press(SetBase(Base::Hex));
        assert!(c.enabled(Digit(10)) && c.enabled(Digit(15)));
        c.press(SetBase(Base::Oct));
        assert!(c.enabled(Digit(7)) && !c.enabled(Digit(8)));
        c.press(SetBase(Base::Bin));
        assert!(c.enabled(Digit(1)) && !c.enabled(Digit(2)));
    }

    #[test]
    fn decimal_only_keys_are_disabled_outside_decimal() {
        let mut c = Calculator::new();
        c.press(SetMode(Mode::Scientific));
        assert!(c.enabled(Fn(Func::Sin)) && c.enabled(SetAngle(Angle::Radians)) && c.enabled(Point));
        c.press(SetBase(Base::Hex));
        for k in [
            Fn(Func::Sin),
            Fn(Func::Ln),
            Pi,
            Exp,
            Dms,
            Point,
            Percent,
            SetAngle(Angle::Radians),
            Inv,
            Hyp,
        ] {
            assert!(!c.enabled(k), "{k:?}");
        }
        for k in [
            Add, Mod, And, Or, Xor, Not, Lsh, Int, Open, Close, Sign, Equals, Back, Ce, C, Mr,
        ] {
            assert!(c.enabled(k), "{k:?}");
        }
    }

    #[test]
    fn a_disabled_key_does_nothing() {
        assert_eq!(sci(&[SetBase(Base::Oct), Digit(8)]).text, "0");
        assert_eq!(hex(&[Digit(1), Fn(Func::Sin)]).text, "1");
    }

    #[test]
    fn switching_base_converts_the_value() {
        assert_eq!(sci(&[Digit(2), Digit(5), Digit(5), SetBase(Base::Hex)]).text, "FF");
        assert_eq!(
            sci(&[Digit(2), Digit(5), Digit(5), SetBase(Base::Hex), SetBase(Base::Dec)]).text,
            "255"
        );
        assert_eq!(sci(&[Digit(5), SetBase(Base::Bin)]).text, "101");
        assert_eq!(sci(&[Digit(8), SetBase(Base::Oct)]).text, "10");
    }

    #[test]
    fn negatives_show_as_twos_complement() {
        assert_eq!(sci(&[Digit(1), Sign, SetBase(Base::Hex)]).text, "FFFFFFFFFFFFFFFF");
        assert_eq!(hex(&[Digit(5), Sign]).text, "FFFFFFFFFFFFFFFB");
        let v = sci(&[Digit(1), Sign, SetBase(Base::Hex), SetBase(Base::Dec)]);
        assert_eq!(v.text, "-1");
    }

    #[test]
    fn a_fraction_is_truncated_on_the_way_to_another_base() {
        assert_eq!(sci(&[Digit(3), Point, Digit(7), SetBase(Base::Bin)]).text, "11");
        let v = sci(&[Digit(3), Point, Digit(7), SetBase(Base::Bin), SetBase(Base::Dec)]);
        assert_eq!(v.text, "3");
    }

    #[test]
    fn a_value_past_64_bits_wraps_without_panicking() {
        let v = sci(&[[Digit(9); 20].as_slice(), &[SetBase(Base::Hex)]].concat());
        assert!(v.text.len() <= 16 && v.error.is_none());
    }

    #[test]
    fn the_full_64_bit_range_is_exact() {
        let max = [[Digit(7)].as_slice(), &[f(); 15]].concat();
        assert_eq!(hex(&max).text, "7FFFFFFFFFFFFFFF");
        assert_eq!(
            hex(&[&max[..], &[Add, Digit(1), Equals]].concat()).text,
            "8000000000000000"
        );
        assert_eq!(hex(&[f(); 16]).text, "FFFFFFFFFFFFFFFF");
        assert_eq!(hex(&[&[f(); 16][..], &[Add, Digit(1), Equals]].concat()).text, "0");
    }

    #[test]
    fn a_digit_past_64_bits_is_ignored() {
        assert_eq!(hex(&[f(); 17]).text, "FFFFFFFFFFFFFFFF");
        assert_eq!(sci(&[SetBase(Base::Bin), Digit(1), Digit(1)]).text, "11");
    }

    #[test]
    fn integer_division_truncates_and_zero_is_an_error() {
        assert_eq!(hex(&[Digit(7), Div, Digit(2), Equals]).text, "3");
        assert_eq!(
            hex(&[Digit(7), Div, Digit(0), Equals]).error,
            Some("Cannot divide by zero")
        );
    }

    #[test]
    fn logic_operators() {
        assert_eq!(sci(&[Digit(1), Lsh, Digit(3), Equals]).text, "8");
        assert_eq!(sci(&[Digit(7), Mod, Digit(3), Equals]).text, "1");
        assert_eq!(sci(&[Digit(1), Digit(2), And, Digit(1), Digit(0), Equals]).text, "8");
        assert_eq!(sci(&[Digit(1), Digit(2), Or, Digit(3), Equals]).text, "15");
        assert_eq!(sci(&[Digit(1), Digit(2), Xor, Digit(1), Digit(0), Equals]).text, "6");
        assert_eq!(sci(&[Digit(0), Not]).text, "-1");
        assert_eq!(sci(&[Digit(5), Not]).text, "-6");
    }

    #[test]
    fn logic_operators_work_on_the_integer_part() {
        assert_eq!(sci(&[Digit(7), Point, Digit(5), Mod, Digit(2), Equals]).text, "1");
        assert_eq!(sci(&[Digit(3), Point, Digit(9), Int]).text, "3");
    }

    #[test]
    fn mod_by_zero_is_an_error() {
        assert_eq!(
            sci(&[Digit(7), Mod, Digit(0), Equals]).error,
            Some("Cannot divide by zero")
        );
    }

    #[test]
    fn logic_precedence_sits_below_arithmetic() {
        assert_eq!(sci(&[Digit(2), Add, Digit(3), Lsh, Digit(1), Equals]).text, "10");
        assert_eq!(sci(&[Digit(1), Or, Digit(6), And, Digit(3), Equals]).text, "3");
    }

    #[test]
    fn base_selection_needs_scientific_and_standard_returns_to_decimal() {
        assert_eq!(view_after(&[SetBase(Base::Hex)]).base, Base::Dec);
        let mut c = Calculator::new();
        c.press(SetMode(Mode::Scientific));
        c.press(SetBase(Base::Hex));
        c.press(SetMode(Mode::Standard));
        assert_eq!(c.view().base, Base::Dec);
    }

    #[test]
    fn memory_stores_and_recalls() {
        let v = view_after(&[Digit(5), Ms, C, Mr]);
        assert_eq!((v.text.as_str(), v.memory), ("5", true));
    }

    #[test]
    fn memory_adds_to_itself() {
        assert_eq!(run(&[Digit(5), Ms, Digit(3), Mplus, Mr]), "8");
        assert_eq!(run(&[Digit(3), Mplus, Digit(4), Mplus, Mr]), "7");
    }

    #[test]
    fn memory_clears() {
        assert!(!view_after(&[Digit(5), Ms, Mc]).memory);
        assert_eq!(run(&[Digit(5), Ms, Mc, Mr]), "0");
    }

    #[test]
    fn storing_zero_leaves_the_indicator_off() {
        assert!(!view_after(&[Digit(0), Ms]).memory);
    }

    #[test]
    fn memory_survives_clear_and_a_mode_switch() {
        assert_eq!(run(&[Digit(5), Ms, C, SetMode(Mode::Scientific), Mr]), "5");
    }

    #[test]
    fn recall_feeds_the_next_operator() {
        assert_eq!(run(&[Digit(5), Ms, Digit(2), Mul, Mr, Equals]), "10");
    }

    #[test]
    fn memory_follows_the_base() {
        assert_eq!(hex(&[f(), f(), Ms, C, Mr]).text, "FF");
        assert_eq!(sci(&[Digit(3), Point, Digit(7), Ms, SetBase(Base::Hex), Mr]).text, "3");
    }

    fn stats(keys: &[Key]) -> View {
        sci(&[&[Sta][..], keys].concat())
    }

    #[test]
    fn statistics_keys_wait_for_sta() {
        let mut c = Calculator::new();
        c.press(SetMode(Mode::Scientific));
        for k in [Ave, Sum, S, Dat] {
            assert!(!c.enabled(k), "{k:?}");
        }
        assert!(!c.view().sta);
        c.press(Sta);
        for k in [Ave, Sum, S, Dat] {
            assert!(c.enabled(k), "{k:?}");
        }
        assert!(c.view().sta);
    }

    #[test]
    fn average_sum_and_sample_deviation() {
        let data = [Digit(2), Dat, Digit(4), Dat, Digit(6), Dat];
        assert_eq!(stats(&[&data[..], &[Ave]].concat()).text, "4");
        assert_eq!(stats(&[&data[..], &[Sum]].concat()).text, "12");
        assert_eq!(stats(&[&data[..], &[S]].concat()).text, "2");
    }

    #[test]
    fn inverse_gives_the_square_forms_and_population_deviation() {
        let data = [Digit(2), Dat, Digit(4), Dat, Digit(6), Dat];
        assert_eq!(stats(&[&data[..], &[Inv, Ave]].concat()).text, "18.6666666666667");
        assert_eq!(stats(&[&data[..], &[Inv, Sum]].concat()).text, "56");
        assert_eq!(stats(&[&data[..], &[Inv, S]].concat()).text, "1.63299316185545");
    }

    #[test]
    fn sta_again_and_clear_keep_the_data() {
        let keys = [Digit(2), Dat, Sta, C, Ave];
        assert_eq!(stats(&keys).text, "2");
    }

    #[test]
    fn deviation_of_one_value_is_invalid() {
        assert_eq!(stats(&[Digit(5), Dat, S]).error, Some("Invalid input for function"));
        assert_eq!(stats(&[Ave]).error, Some("Invalid input for function"));
        assert_eq!(stats(&[Sum]).text, "0");
    }

    #[test]
    fn the_data_can_be_read_and_the_session_ended() {
        let mut c = Calculator::new();
        c.press(SetMode(Mode::Scientific));
        c.press(Sta);
        for k in [Digit(2), Dat, Digit(4), Dat] {
            c.press(k);
        }
        assert_eq!(c.stats_data(), [2.0, 4.0]);
        c.end_stats();
        assert!(!c.view().sta && c.stats_data().is_empty() && !c.enabled(Ave));
    }

    #[test]
    fn leaving_scientific_ends_the_session() {
        let mut c = Calculator::new();
        c.press(SetMode(Mode::Scientific));
        c.press(Sta);
        c.press(SetMode(Mode::Standard));
        assert!(!c.view().sta);
    }

    #[test]
    fn statistics_are_decimal_only() {
        assert!(!hex(&[]).sta);
        let mut c = Calculator::new();
        c.press(SetMode(Mode::Scientific));
        c.press(SetBase(Base::Hex));
        assert!(!c.enabled(Sta));
    }

    fn pasted(text: &str) -> (bool, String) {
        let mut c = Calculator::new();
        let ok = c.paste(text);
        (ok, c.view().text)
    }

    #[test]
    fn copy_gives_the_display_without_grouping() {
        let mut c = Calculator::new();
        for d in [1, 2, 3, 4, 5, 6, 7] {
            c.press(Digit(d));
        }
        assert_eq!(c.view().text, "1,234,567");
        assert_eq!(c.copy_text(), "1234567");
        c.press(Add);
        c.press(Digit(1));
        c.press(Equals);
        assert_eq!(c.copy_text(), "1234568");
    }

    #[test]
    fn copy_follows_the_base_and_keeps_a_typed_fraction() {
        let mut c = Calculator::new();
        c.press(SetMode(Mode::Scientific));
        c.press(SetBase(Base::Hex));
        c.press(Digit(15));
        assert_eq!(c.copy_text(), "F");
        assert_eq!(run(&[Digit(1), Point, Digit(5), Digit(0)]), "1.50");
    }

    #[test]
    fn paste_takes_a_number() {
        assert_eq!(pasted("42"), (true, "42".into()));
        assert_eq!(pasted("  12 "), (true, "12".into()));
        assert_eq!(pasted("1,234.5"), (true, "1,234.5".into()));
        assert_eq!(pasted("-5"), (true, "-5".into()));
        assert_eq!(pasted("1e3"), (true, "1,000".into()));
    }

    #[test]
    fn paste_ignores_anything_else() {
        for junk in [
            "abc", "", "   ", "1e999", "inf", "NaN", ".", "-", "1.2.3", "12abc", "0x10",
        ] {
            assert_eq!(pasted(junk), (false, "0".into()), "{junk:?}");
        }
    }

    #[test]
    fn a_rejected_paste_leaves_the_calculation_alone() {
        let mut c = Calculator::new();
        c.press(Digit(7));
        assert!(!c.paste("abc"));
        assert_eq!(c.view().text, "7");
    }

    #[test]
    fn a_pasted_number_is_an_operand() {
        let mut c = Calculator::new();
        c.press(Digit(5));
        c.press(Add);
        assert!(c.paste("3"));
        c.press(Equals);
        assert_eq!(c.view().text, "8");
    }

    #[test]
    fn paste_reads_digits_in_the_current_base() {
        let mut c = Calculator::new();
        c.press(SetMode(Mode::Scientific));
        c.press(SetBase(Base::Hex));
        assert!(c.paste("ff"));
        assert_eq!(c.view().text, "FF");
        assert!(!c.paste("xyz") && !c.paste("1.5"));
        c.press(SetBase(Base::Bin));
        assert!(!c.paste("12") && c.paste("101"));
        assert_eq!(c.view().text, "101");
    }

    #[test]
    fn paste_works_after_an_error() {
        let mut c = Calculator::new();
        for k in [Digit(1), Div, Digit(0), Equals] {
            c.press(k);
        }
        assert!(c.paste("9"));
        assert_eq!((c.view().text.as_str(), c.view().error), ("9", None));
    }

    #[test]
    fn a_typed_exponent_that_overflows_is_not_accepted() {
        assert_eq!(sci(&[Digit(1), Exp, Digit(9), Digit(9), Digit(9)]).text, "1e+99");
        let v = sci(&[Digit(1), Exp, Digit(9), Digit(9), Digit(9), Equals]);
        assert_eq!((v.text.as_str(), v.error), ("1e+99", None));
        assert_eq!(sci(&[Digit(5), Exp, Digit(3), Digit(0), Digit(8)]).text, "5e+30");
    }

    #[test]
    fn percent_that_overflows_is_an_error() {
        let mut keys = [Digit(9); 32].to_vec();
        keys.push(Mul);
        keys.extend([Digit(9); 32]);
        keys.extend([Equals; 6]);
        keys.extend([Mul, Percent]);
        let v = view_after(&keys);
        assert_eq!(v.error, Some("Invalid input for function"));
        assert!(!v.text.contains("inf") && !v.text.contains("NaN"));
    }

    #[test]
    fn a_statistic_that_overflows_is_an_error() {
        let big = [Digit(1), Exp, Digit(3), Digit(0), Digit(8), Dat];
        let keys = [&[Sta][..], &big, &big, &[Sum]].concat();
        assert_eq!(sci(&keys).error, Some("Invalid input for function"));
    }

    #[test]
    fn memory_and_int_never_carry_an_infinity() {
        let v = sci(&[Digit(1), Exp, Digit(9), Digit(9), Digit(9), Ms, C, Mr, Int]);
        assert!(v.error.is_none() && !v.text.contains("inf"));
    }

    #[test]
    fn a_closed_group_is_the_result_and_equals_does_not_repeat_it() {
        assert_eq!(sci(&[Open, Digit(2), Add, Digit(3), Close, Equals]).text, "5");
        assert_eq!(sci(&[Open, Digit(2), Add, Close, Equals]).text, "4");
        assert_eq!(
            sci(&[Open, Digit(2), Add, Digit(3), Close, Mul, Digit(4), Equals]).text,
            "20"
        );
    }

    #[test]
    fn a_group_inside_a_calculation_still_finishes_it() {
        let keys = [Digit(2), Mul, Open, Digit(3), Add, Digit(4), Close, Equals];
        assert_eq!(sci(&keys).text, "14");
        assert_eq!(sci(&[&keys[..], &[Equals]].concat()).text, "98");
    }

    #[test]
    fn a_group_after_an_earlier_result_does_not_inherit_its_operation() {
        let keys = [
            Digit(5),
            Add,
            Digit(3),
            Equals,
            Open,
            Digit(2),
            Add,
            Digit(3),
            Close,
            Equals,
        ];
        assert_eq!(sci(&keys).text, "5");
    }

    #[test]
    fn selectors_still_work_while_an_error_shows() {
        let boom = [Digit(1), Div, Digit(0), Equals];
        let v = view_after(&[&boom[..], &[SetMode(Mode::Scientific)]].concat());
        assert_eq!((v.mode, v.error), (Mode::Scientific, None));
        let v = sci(&[&boom[..], &[SetBase(Base::Hex)]].concat());
        assert_eq!((v.base, v.error), (Base::Hex, None));
        let v = sci(&[&boom[..], &[SetAngle(Angle::Radians)]].concat());
        assert_eq!((v.angle, v.error), (Angle::Radians, None));
    }

    #[test]
    fn other_keys_are_still_swallowed_while_an_error_shows() {
        let v = view_after(&[Digit(1), Div, Digit(0), Equals, Add]);
        assert_eq!((v.error, v.expr.as_str()), (None, ""));
    }

    #[test]
    fn standard_leaves_the_scientific_keys_alone() {
        let c = Calculator::new();
        for k in [
            Fn(Func::Sin),
            Fn(Func::XPowY),
            Fn(Func::Fact),
            Pi,
            Exp,
            Dms,
            Fe,
            Inv,
            Hyp,
            Open,
            Close,
            Mod,
            And,
            Or,
            Xor,
            Lsh,
            Not,
            Int,
            Sta,
            SetBase(Base::Hex),
            SetAngle(Angle::Radians),
        ] {
            assert!(!c.enabled(k), "{k:?}");
        }
        for k in [
            Digit(9),
            Point,
            Sign,
            Add,
            Sub,
            Mul,
            Div,
            Equals,
            Percent,
            Fn(Func::Sqrt),
            Fn(Func::Recip),
            Mr,
            Mplus,
        ] {
            assert!(c.enabled(k), "{k:?}");
        }
        assert_eq!(run(&[Digit(9), Fn(Func::Sin)]), "9");
        assert_eq!(run(&[Digit(5), Not]), "5");
    }

    #[test]
    fn the_angle_chosen_before_scientific_is_kept() {
        let mut c = Calculator::new();
        c.set_angle(Angle::Radians);
        c.press(SetMode(Mode::Scientific));
        assert_eq!(c.view().angle, Angle::Radians);
    }
}
