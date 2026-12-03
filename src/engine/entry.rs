//! The number being typed, kept as text so trailing zeros and a bare point survive until it is used.

use super::Base;

const MAX_DIGITS: usize = 32;

/// Appends digit `d` if the base allows it and the number is not already too long.
pub fn push_digit(text: &mut String, d: u8, base: Base) {
    if u32::from(d) >= base.radix() || text.chars().filter(char::is_ascii_alphanumeric).count() >= MAX_DIGITS {
        return;
    }
    let c = char::from_digit(u32::from(d), 16)
        .expect("digit below 16")
        .to_ascii_uppercase();
    if text == "0" {
        text.clear();
    } else if text == "-0" {
        *text = "-".into();
    }
    text.push(c);
    // A non-decimal number is a 64-bit integer, and a decimal one must stay a finite f64 (1e+999 is not one);
    // a digit that would break that is dropped.
    let fits = match base {
        Base::Dec => parse(text).is_finite(),
        _ => u64::from_str_radix(text, base.radix()).is_ok(),
    };
    if !fits {
        text.pop();
    }
}

/// Starts or continues a fraction; only decimal numbers have one.
pub fn push_point(text: &mut String, base: Base) {
    if base == Base::Dec && !text.contains(['.', 'e']) {
        text.push('.');
    }
}

/// Starts an exponent; only decimal numbers have one.
pub fn push_exp(text: &mut String, base: Base) {
    if base == Base::Dec && !text.contains('e') {
        text.push_str("e+");
    }
}

/// Flips the sign of the number, or of its exponent once one has been started.
pub fn toggle_sign(text: &mut String) {
    if let Some(e) = text.find('e') {
        let flipped = if text[e + 1..].starts_with('-') { "+" } else { "-" };
        if text.len() > e + 1 {
            text.replace_range(e + 1..e + 2, flipped);
        }
        return;
    }
    if text == "0" {
        return;
    }
    if text.starts_with('-') {
        text.remove(0);
    } else {
        text.insert(0, '-');
    }
}

/// Drops the last character; a number that empties out becomes `0`.
pub fn back(text: &mut String) {
    text.pop();
    if text.is_empty() || text == "-" {
        *text = "0".into();
    }
}

/// The typed number as a decimal value.
pub fn parse(text: &str) -> f64 {
    // A number whose exponent is still being typed ("1e+") counts as its mantissa.
    text.trim_end_matches(['e', '+', '-']).parse().unwrap_or(0.0)
}

/// The typed number of a non-decimal base as a 64-bit two's complement value.
pub fn parse_int(text: &str, base: Base) -> i64 {
    u64::from_str_radix(text, base.radix()).map_or(0, |u| u as i64)
}

/// The typed number as shown: thousands grouped, a trailing point or zeros kept.
pub fn show(text: &str, grouping: bool) -> String {
    if !grouping || text.contains('e') {
        return text.into();
    }
    let (sign, rest) = text.strip_prefix('-').map_or(("", text), |r| ("-", r));
    let (int, frac) = rest.split_once('.').map_or((rest, None), |(i, f)| (i, Some(f)));
    let mut out = String::from(sign);
    for (i, c) in int.chars().enumerate() {
        if i > 0 && (int.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    if let Some(f) = frac {
        out.push('.');
        out.push_str(f);
    }
    out
}
