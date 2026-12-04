//! The physical keyboard as calculator keys.

use iced::keyboard::key::Named;

use crate::engine::{Angle, Base, Func, Key, Mode};

/// The name `key_for` knows a key by ("enter", "f9", "7"), or `None` for a key that is not named there.
pub fn name(key: &iced::keyboard::Key) -> Option<String> {
    use iced::keyboard::Key::{Character, Named as Special};
    Some(match key {
        Special(Named::Enter) => "enter".into(),
        Special(Named::Escape) => "escape".into(),
        Special(Named::Delete) => "delete".into(),
        Special(Named::Backspace) => "backspace".into(),
        Special(Named::F2) => "f2".into(),
        Special(Named::F3) => "f3".into(),
        Special(Named::F4) => "f4".into(),
        Special(Named::F5) => "f5".into(),
        Special(Named::F6) => "f6".into(),
        Special(Named::F7) => "f7".into(),
        Special(Named::F8) => "f8".into(),
        Special(Named::F9) => "f9".into(),
        Character(c) => c.to_lowercase(),
        _ => return None,
    })
}

/// The calculator key for a keystroke, if it has one. `key` is the key's name ("enter", "7"), `key_char` the
/// character it types ("+" for Shift and "="), which decides the operators, and `ctrl` whether Ctrl (Cmd on
/// macOS) is held. The map is XP's, except that Ctrl+U is `s` (the deviation) and Ctrl+1 / Ctrl+2 pick the mode.
pub fn key_for(key: &str, key_char: Option<&str>, ctrl: bool) -> Option<Key> {
    if ctrl {
        return Some(match key {
            "l" => Key::Mc,
            "r" => Key::Mr,
            "m" => Key::Ms,
            "p" => Key::Mplus,
            "s" => Key::Sta,
            "a" => Key::Ave,
            "t" => Key::Sum,
            "u" => Key::S,
            "d" => Key::Dat,
            "1" => Key::SetMode(Mode::Standard),
            "2" => Key::SetMode(Mode::Scientific),
            _ => return None,
        });
    }
    match key {
        "enter" => return Some(Key::Equals),
        "escape" => return Some(Key::C),
        "delete" => return Some(Key::Ce),
        "backspace" => return Some(Key::Back),
        "f9" => return Some(Key::Sign),
        "f2" => return Some(Key::SetAngle(Angle::Degrees)),
        "f3" => return Some(Key::SetAngle(Angle::Radians)),
        "f4" => return Some(Key::SetAngle(Angle::Grads)),
        "f5" => return Some(Key::SetBase(Base::Hex)),
        "f6" => return Some(Key::SetBase(Base::Dec)),
        "f7" => return Some(Key::SetBase(Base::Oct)),
        "f8" => return Some(Key::SetBase(Base::Bin)),
        _ => {}
    }
    let mut chars = key_char.unwrap_or(key).chars();
    let c = chars.next().filter(|_| chars.next().is_none())?;
    // Hex digits first: A to F are digits, so none of them can be a function letter.
    if let Some(d) = c.to_digit(16) {
        return Some(Key::Digit(d as u8));
    }
    Some(match c.to_ascii_lowercase() {
        '.' | ',' => Key::Point,
        '+' => Key::Add,
        '-' => Key::Sub,
        '*' => Key::Mul,
        '/' => Key::Div,
        '=' => Key::Equals,
        '%' => Key::Percent,
        '(' => Key::Open,
        ')' => Key::Close,
        '@' => Key::Fn(Func::Sqrt),
        '!' => Key::Fn(Func::Fact),
        '#' => Key::Fn(Func::Cube),
        ':' => Key::Mod,
        '&' => Key::And,
        '|' => Key::Or,
        '^' => Key::Xor,
        '~' => Key::Not,
        '<' => Key::Lsh,
        ';' => Key::Int,
        's' => Key::Fn(Func::Sin),
        'o' => Key::Fn(Func::Cos),
        't' => Key::Fn(Func::Tan),
        'n' => Key::Fn(Func::Ln),
        'l' => Key::Fn(Func::Log),
        'y' => Key::Fn(Func::XPowY),
        'q' => Key::Fn(Func::Square),
        'r' => Key::Fn(Func::Recip),
        'p' => Key::Pi,
        'i' => Key::Inv,
        'h' => Key::Hyp,
        'x' => Key::Exp,
        'm' => Key::Dms,
        'v' => Key::Fe,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{Angle, Base, Func, Mode};

    fn plain(key: &str, key_char: Option<&str>) -> Option<Key> {
        key_for(key, key_char, false)
    }

    fn ctrl(key: &str) -> Option<Key> {
        key_for(key, None, true)
    }

    #[test]
    fn iced_keys_get_the_names_the_map_uses() {
        use iced::keyboard::Key as K;
        assert_eq!(name(&K::Named(Named::Enter)).as_deref(), Some("enter"));
        assert_eq!(name(&K::Named(Named::F9)).as_deref(), Some("f9"));
        assert_eq!(name(&K::Character("A".into())).as_deref(), Some("a"));
        assert_eq!(name(&K::Named(Named::Tab)), None);
        assert_eq!(name(&K::Unidentified), None);
    }

    #[test]
    fn digits() {
        for d in 0..=9u8 {
            assert_eq!(plain(&d.to_string(), Some(&d.to_string())), Some(Key::Digit(d)));
        }
        assert_eq!(plain("7", None), Some(Key::Digit(7)));
    }

    #[test]
    fn hex_digits_in_either_case() {
        assert_eq!(plain("a", Some("a")), Some(Key::Digit(10)));
        assert_eq!(plain("a", Some("A")), Some(Key::Digit(10)));
        assert_eq!(plain("f", None), Some(Key::Digit(15)));
    }

    #[test]
    fn point_accepts_either_separator() {
        assert_eq!(plain(".", Some(".")), Some(Key::Point));
        assert_eq!(plain(",", Some(",")), Some(Key::Point));
    }

    #[test]
    fn operators() {
        assert_eq!(plain("-", Some("-")), Some(Key::Sub));
        assert_eq!(plain("/", Some("/")), Some(Key::Div));
        assert_eq!(plain("%", Some("%")), Some(Key::Percent));
        assert_eq!(plain("=", Some("=")), Some(Key::Equals));
    }

    #[test]
    fn shifted_keys_follow_the_character_they_type() {
        assert_eq!(plain("=", Some("+")), Some(Key::Add));
        assert_eq!(plain("8", Some("*")), Some(Key::Mul));
        assert_eq!(plain("9", Some("(")), Some(Key::Open));
        assert_eq!(plain("0", Some(")")), Some(Key::Close));
    }

    #[test]
    fn named_keys() {
        assert_eq!(plain("enter", Some("\n")), Some(Key::Equals));
        assert_eq!(plain("enter", None), Some(Key::Equals));
        assert_eq!(plain("escape", None), Some(Key::C));
        assert_eq!(plain("delete", None), Some(Key::Ce));
        assert_eq!(plain("backspace", None), Some(Key::Back));
    }

    #[test]
    fn other_keys_do_nothing() {
        assert_eq!(plain("z", Some("z")), None);
        assert_eq!(plain("space", Some(" ")), None);
        assert_eq!(plain("tab", None), None);
        assert_eq!(plain("left", None), None);
    }

    #[test]
    fn function_letters_work_in_either_case() {
        let table = [
            ("s", Func::Sin),
            ("o", Func::Cos),
            ("t", Func::Tan),
            ("n", Func::Ln),
            ("l", Func::Log),
            ("y", Func::XPowY),
            ("q", Func::Square),
            ("r", Func::Recip),
        ];
        for (letter, func) in table {
            assert_eq!(plain(letter, Some(letter)), Some(Key::Fn(func)), "{letter}");
            assert_eq!(
                plain(letter, Some(&letter.to_uppercase())),
                Some(Key::Fn(func)),
                "{letter} shifted"
            );
        }
        assert_eq!(plain("p", Some("p")), Some(Key::Pi));
        assert_eq!(plain("i", Some("i")), Some(Key::Inv));
        assert_eq!(plain("h", Some("h")), Some(Key::Hyp));
        assert_eq!(plain("x", Some("x")), Some(Key::Exp));
        assert_eq!(plain("m", Some("m")), Some(Key::Dms));
        assert_eq!(plain("v", Some("v")), Some(Key::Fe));
    }

    #[test]
    fn hex_letters_stay_digits() {
        assert_eq!(plain("d", Some("d")), Some(Key::Digit(13)));
        assert_eq!(plain("e", Some("E")), Some(Key::Digit(14)));
    }

    #[test]
    fn symbols_give_the_rest_of_the_keys() {
        assert_eq!(plain("2", Some("@")), Some(Key::Fn(Func::Sqrt)));
        assert_eq!(plain("1", Some("!")), Some(Key::Fn(Func::Fact)));
        assert_eq!(plain("3", Some("#")), Some(Key::Fn(Func::Cube)));
        assert_eq!(plain(";", Some(":")), Some(Key::Mod));
        assert_eq!(plain("7", Some("&")), Some(Key::And));
        assert_eq!(plain("\\", Some("|")), Some(Key::Or));
        assert_eq!(plain("6", Some("^")), Some(Key::Xor));
        assert_eq!(plain("`", Some("~")), Some(Key::Not));
        assert_eq!(plain(",", Some("<")), Some(Key::Lsh));
        assert_eq!(plain(";", Some(";")), Some(Key::Int));
    }

    #[test]
    fn function_keys_pick_the_sign_the_base_and_the_angle() {
        assert_eq!(plain("f9", None), Some(Key::Sign));
        assert_eq!(plain("f5", None), Some(Key::SetBase(Base::Hex)));
        assert_eq!(plain("f6", None), Some(Key::SetBase(Base::Dec)));
        assert_eq!(plain("f7", None), Some(Key::SetBase(Base::Oct)));
        assert_eq!(plain("f8", None), Some(Key::SetBase(Base::Bin)));
        assert_eq!(plain("f2", None), Some(Key::SetAngle(Angle::Degrees)));
        assert_eq!(plain("f3", None), Some(Key::SetAngle(Angle::Radians)));
        assert_eq!(plain("f4", None), Some(Key::SetAngle(Angle::Grads)));
    }

    #[test]
    fn control_keys_reach_memory_statistics_and_the_mode() {
        assert_eq!(ctrl("l"), Some(Key::Mc));
        assert_eq!(ctrl("r"), Some(Key::Mr));
        assert_eq!(ctrl("m"), Some(Key::Ms));
        assert_eq!(ctrl("p"), Some(Key::Mplus));
        assert_eq!(ctrl("s"), Some(Key::Sta));
        assert_eq!(ctrl("a"), Some(Key::Ave));
        assert_eq!(ctrl("t"), Some(Key::Sum));
        assert_eq!(ctrl("u"), Some(Key::S));
        assert_eq!(ctrl("d"), Some(Key::Dat));
        assert_eq!(ctrl("1"), Some(Key::SetMode(Mode::Standard)));
        assert_eq!(ctrl("2"), Some(Key::SetMode(Mode::Scientific)));
    }

    #[test]
    fn other_control_combinations_do_nothing() {
        for key in ["x", "7", "enter", "f", "z"] {
            assert_eq!(ctrl(key), None, "{key}");
        }
    }
}
