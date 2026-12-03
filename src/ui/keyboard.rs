//! The physical keyboard as calculator keys.

use crate::engine::Key;

/// The calculator key for a keystroke, if it has one. `key` is the key's name ("enter", "7") and `key_char`
/// the character it types ("+" for Shift and "="), which is what decides the operators.
pub fn key_for(key: &str, key_char: Option<&str>) -> Option<Key> {
    match key {
        "enter" => return Some(Key::Equals),
        "escape" => return Some(Key::C),
        "delete" => return Some(Key::Ce),
        "backspace" => return Some(Key::Back),
        _ => {}
    }
    let mut chars = key_char.unwrap_or(key).chars();
    let c = chars.next().filter(|_| chars.next().is_none())?;
    Some(match c {
        '.' | ',' => Key::Point,
        '+' => Key::Add,
        '-' => Key::Sub,
        '*' => Key::Mul,
        '/' => Key::Div,
        '=' => Key::Equals,
        '%' => Key::Percent,
        '(' => Key::Open,
        ')' => Key::Close,
        _ => Key::Digit(c.to_digit(16)? as u8),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digits() {
        for d in 0..=9u8 {
            assert_eq!(key_for(&d.to_string(), Some(&d.to_string())), Some(Key::Digit(d)));
        }
        assert_eq!(key_for("7", None), Some(Key::Digit(7)));
    }

    #[test]
    fn hex_digits_in_either_case() {
        assert_eq!(key_for("a", Some("a")), Some(Key::Digit(10)));
        assert_eq!(key_for("a", Some("A")), Some(Key::Digit(10)));
        assert_eq!(key_for("f", None), Some(Key::Digit(15)));
    }

    #[test]
    fn point_accepts_either_separator() {
        assert_eq!(key_for(".", Some(".")), Some(Key::Point));
        assert_eq!(key_for(",", Some(",")), Some(Key::Point));
    }

    #[test]
    fn operators() {
        assert_eq!(key_for("-", Some("-")), Some(Key::Sub));
        assert_eq!(key_for("/", Some("/")), Some(Key::Div));
        assert_eq!(key_for("%", Some("%")), Some(Key::Percent));
        assert_eq!(key_for("=", Some("=")), Some(Key::Equals));
    }

    #[test]
    fn shifted_keys_follow_the_character_they_type() {
        assert_eq!(key_for("=", Some("+")), Some(Key::Add));
        assert_eq!(key_for("8", Some("*")), Some(Key::Mul));
        assert_eq!(key_for("9", Some("(")), Some(Key::Open));
        assert_eq!(key_for("0", Some(")")), Some(Key::Close));
    }

    #[test]
    fn named_keys() {
        assert_eq!(key_for("enter", Some("\n")), Some(Key::Equals));
        assert_eq!(key_for("enter", None), Some(Key::Equals));
        assert_eq!(key_for("escape", None), Some(Key::C));
        assert_eq!(key_for("delete", None), Some(Key::Ce));
        assert_eq!(key_for("backspace", None), Some(Key::Back));
    }

    #[test]
    fn other_keys_do_nothing() {
        assert_eq!(key_for("x", Some("x")), None);
        assert_eq!(key_for("space", Some(" ")), None);
        assert_eq!(key_for("tab", None), None);
        assert_eq!(key_for("left", None), None);
    }
}
