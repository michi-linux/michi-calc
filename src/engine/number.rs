use super::Base;

/// Formats `value` with 15 significant digits, optionally grouping thousands and forcing exponent form.
pub fn format(value: f64, grouping: bool, sci: bool) -> String {
    // The engine never stores a non-finite value; this keeps a mistake there from becoming a panic below.
    if value == 0.0 || !value.is_finite() {
        return "0".into();
    }
    let sign = if value < 0.0 { "-" } else { "" };
    // `{:e}` with 14 decimals rounds to exactly 15 significant digits: "d.dddddddddddddde<exp>".
    let text = std::format!("{:.14e}", value.abs());
    let (mantissa, exp) = text.split_once('e').expect("exponent form");
    let exp: i32 = exp.parse().expect("integer exponent");
    let digits: String = mantissa.chars().filter(|c| *c != '.').collect();
    let digits = digits.trim_end_matches('0');
    let digits = if digits.is_empty() { "0" } else { digits };

    if sci || !(-7..16).contains(&exp) {
        let (first, rest) = digits.split_at(1);
        let point = if rest.is_empty() { "" } else { "." };
        return std::format!(
            "{sign}{first}{point}{rest}e{}{}",
            if exp < 0 { "-" } else { "+" },
            exp.abs()
        );
    }

    let (int, frac) = if exp >= 0 {
        let int_len = exp as usize + 1;
        let padded = std::format!("{digits:0<int_len$}");
        (padded[..int_len].to_string(), padded[int_len..].to_string())
    } else {
        (
            "0".to_string(),
            std::format!("{}{digits}", "0".repeat((-exp - 1) as usize)),
        )
    };
    let int = if grouping { group(&int) } else { int };
    let point = if frac.is_empty() { "" } else { "." };
    std::format!("{sign}{int}{point}{frac}")
}

fn group(int: &str) -> String {
    let mut out = String::new();
    for (i, c) in int.chars().enumerate() {
        if i > 0 && (int.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// A value in both views: the decimal one, and the 64-bit integer one that Hex, Oct and Bin (and the logic
/// operators) use. Keeping both lets a 64-bit integer stay exact, which an `f64` alone cannot.
#[derive(Debug, Clone, Copy)]
pub struct Num {
    pub f: f64,
    pub i: i64,
}

impl Num {
    pub const ZERO: Num = Num { f: 0.0, i: 0 };

    pub fn from_f(f: f64) -> Num {
        Num { f, i: wrap(f) }
    }

    pub fn from_i(i: i64) -> Num {
        Num { f: i as f64, i }
    }
}

/// The integer part of `f` as a 64-bit two's complement value; anything wider wraps.
pub fn wrap(f: f64) -> i64 {
    (f.trunc() as i128) as i64
}

/// `value` as the digits of a non-decimal base, negatives in two's complement.
pub fn format_int(value: i64, base: Base) -> String {
    match base {
        Base::Hex => std::format!("{:X}", value as u64),
        Base::Oct => std::format!("{:o}", value as u64),
        Base::Bin => std::format!("{:b}", value as u64),
        Base::Dec => value.to_string(),
    }
}

/// A number pasted as text, read in `base`; `None` when it is not one. Spaces and `,` grouping are ignored.
pub fn parse_text(text: &str, base: Base) -> Option<Num> {
    let text: String = text.trim().chars().filter(|c| *c != ',').collect();
    if base == Base::Dec {
        // Only digits and number punctuation: Rust would also accept "inf" and "NaN".
        if !text.chars().all(|c| c.is_ascii_digit() || ".-+eE".contains(c)) {
            return None;
        }
        let f: f64 = text.parse().ok()?;
        return f.is_finite().then(|| Num::from_f(f));
    }
    let (negative, digits) = text.strip_prefix('-').map_or((false, text.as_str()), |d| (true, d));
    if digits.is_empty() || !digits.chars().all(|c| c.is_digit(base.radix())) {
        return None;
    }
    let value = u64::from_str_radix(digits, base.radix()).ok()? as i64;
    Some(Num::from_i(if negative { value.wrapping_neg() } else { value }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn float_noise_is_rounded_away() {
        assert_eq!(format(0.1 + 0.2, true, false), "0.3");
    }

    #[test]
    fn integers_group_thousands() {
        assert_eq!(format(1234567.0, true, false), "1,234,567");
    }

    #[test]
    fn grouping_can_be_off() {
        assert_eq!(format(1234567.0, false, false), "1234567");
    }

    #[test]
    fn huge_values_switch_to_exponent_form() {
        assert_eq!(format(1e20, true, false), "1e+20");
    }

    #[test]
    fn fe_forces_exponent_form() {
        assert_eq!(format(12345.0, true, true), "1.2345e+4");
    }

    #[test]
    fn negative_zero_shows_as_zero() {
        assert_eq!(format(-0.0, true, false), "0");
    }

    #[test]
    fn one_third_keeps_fifteen_significant_digits() {
        assert_eq!(format(1.0 / 3.0, true, false), "0.333333333333333");
    }

    #[test]
    fn non_finite_values_do_not_panic() {
        for v in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
            assert_eq!(format(v, true, false), "0");
        }
    }

    #[test]
    fn negatives_keep_their_sign_and_grouping() {
        assert_eq!(format(-1234.5, true, false), "-1,234.5");
    }
}
