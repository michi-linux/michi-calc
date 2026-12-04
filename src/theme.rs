//! Colour themes: Michi Carbonfox built in, others as TOML files in the themes directory.
//!
//! The format is sysnyan's: a name, a base `mode`, and a `[colors]` table of named tokens with `#RRGGBB` or
//! `#RRGGBBAA` values. A theme gives any of the tokens; the ones it leaves out keep Michi Carbonfox's values.

use std::collections::BTreeMap;
use std::path::Path;

use iced::Color;
use serde::Deserialize;

pub const DEFAULT: &str = "Michi Carbonfox";

const BUILT_IN: &str = include_str!("themes/michi-carbonfox.toml");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Dark,
    Light,
}

#[derive(Debug, Clone)]
// `name` and `mode` are part of the theme format; only the tests read them until a theme picker exists.
#[cfg_attr(not(test), allow(dead_code))]
pub struct Palette {
    pub name: String,
    pub mode: Mode,
    colors: BTreeMap<String, Color>,
}

#[derive(Deserialize)]
struct Raw {
    name: String,
    mode: Mode,
    #[serde(default)]
    colors: BTreeMap<String, String>,
}

/// `#RRGGBB` or `#RRGGBBAA`.
fn colour(text: &str) -> Option<Color> {
    let hex = text.strip_prefix('#')?;
    let value = u32::from_str_radix(hex, 16).ok()?;
    let [a, b, c, d] = value.to_be_bytes();
    match hex.len() {
        6 => Some(Color::from_rgb8(b, c, d)),
        8 => Some(Color::from_rgba8(a, b, c, f32::from(d) / 255.0)),
        _ => None,
    }
}

impl Palette {
    pub fn color(&self, token: &str) -> Color {
        debug_assert!(self.colors.contains_key(token), "unknown theme token {token}");
        self.colors
            .get(token)
            .copied()
            .unwrap_or(Color::from_rgb8(0xFF, 0x00, 0xFF))
    }
}

/// The theme called `name`: a TOML file in `dir`, or the built-in Michi Carbonfox. Anything that goes wrong
/// (no such theme, a file that does not parse, a bad colour) comes back as a warning to show; it never fails.
pub fn load(name: &str, dir: &Path) -> (Palette, Option<String>) {
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "toml"))
        .collect();
    files.sort();
    let mut skipped = Vec::new();
    for path in files {
        let file = path
            .file_name()
            .map_or_else(String::new, |f| f.to_string_lossy().into_owned());
        match std::fs::read_to_string(&path) {
            Err(e) => skipped.push(format!("{file}: {e}")),
            Ok(text) => match toml::from_str::<Raw>(&text) {
                Ok(raw) if raw.name == name => return resolve(raw),
                Ok(_) => {}
                Err(e) => skipped.push(format!("{file}: {}", e.message())),
            },
        }
    }
    let mut warnings = Vec::new();
    if name != DEFAULT {
        warnings.push(format!("theme \"{name}\" not found, using {DEFAULT}"));
    }
    if !skipped.is_empty() {
        warnings.push(format!("skipped theme files: {}", skipped.join("; ")));
    }
    (built_in(), (!warnings.is_empty()).then(|| warnings.join(". ")))
}

/// A user theme laid over the built-in one, so a token it leaves out keeps the built-in value.
fn resolve(raw: Raw) -> (Palette, Option<String>) {
    let mut colors = built_in().colors;
    let mut warnings = Vec::new();
    for (token, value) in raw.colors {
        match (colors.get_mut(&token), colour(&value)) {
            (None, _) => warnings.push(format!("unknown token {token}")),
            (Some(slot), Some(c)) => *slot = c,
            (Some(_), None) => warnings.push(format!("bad colour for {token}: {value}")),
        }
    }
    let warning = (!warnings.is_empty()).then(|| format!("theme {}: {}", raw.name, warnings.join("; ")));
    (
        Palette {
            name: raw.name,
            mode: raw.mode,
            colors,
        },
        warning,
    )
}

fn built_in() -> Palette {
    let raw: Raw = toml::from_str(BUILT_IN).expect("the built-in theme parses");
    let colors = raw
        .colors
        .iter()
        .map(|(k, v)| (k.clone(), colour(v).expect("built-in colours are valid")))
        .collect();
    Palette {
        name: raw.name,
        mode: raw.mode,
        colors,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn hsla(rgba_hex: u32) -> Color {
        let [r, g, b, a] = rgba_hex.to_be_bytes();
        Color::from_rgba8(r, g, b, f32::from(a) / 255.0)
    }

    /// A fresh directory holding the given theme files, removed on drop.
    struct Dir(PathBuf);

    impl Dir {
        fn new(tag: &str, files: &[(&str, &str)]) -> Dir {
            let dir = std::env::temp_dir().join(format!("michi-calc-theme-{}-{tag}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            for (name, text) in files {
                std::fs::write(dir.join(name), text).unwrap();
            }
            Dir(dir)
        }
    }

    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn missing() -> PathBuf {
        std::env::temp_dir().join("michi-calc-no-such-themes-dir")
    }

    #[test]
    fn michi_carbonfox_is_built_in() {
        let (p, warning) = load(DEFAULT, &missing());
        assert_eq!((p.name.as_str(), warning), (DEFAULT, None));
        assert_eq!(p.color("accent"), hsla(0xFF9F43FF));
        assert_eq!(p.color("window"), hsla(0x161616FF));
    }

    #[test]
    fn colours_take_six_or_eight_hex_digits() {
        assert_eq!(colour("#FF9F4333"), Some(hsla(0xFF9F4333)));
        assert!(colour("#FF9F4333").unwrap().a < 0.25);
        assert_eq!(colour("161616"), None);
        assert_eq!(colour("#12345"), None);
        assert_eq!(colour("#GGGGGG"), None);
    }

    #[test]
    fn a_user_theme_loads_by_name() {
        let tokens: String = built_in()
            .colors
            .keys()
            .map(|k| format!("{k} = \"#112233\"\n"))
            .collect();
        let dir = Dir::new(
            "full",
            &[(
                "mine.toml",
                &format!("name = \"Mine\"\nmode = \"light\"\n[colors]\n{tokens}"),
            )],
        );
        let (p, warning) = load("Mine", &dir.0);
        assert_eq!((p.name.as_str(), p.mode, warning), ("Mine", Mode::Light, None));
        assert_eq!(p.color("window"), hsla(0x112233FF));
        assert_eq!(p.color("accent"), hsla(0x112233FF));
    }

    #[test]
    fn a_partial_theme_keeps_the_base_values() {
        let dir = Dir::new(
            "partial",
            &[(
                "p.toml",
                "name = \"P\"\nmode = \"dark\"\n[colors]\nwindow = \"#010203\"\n",
            )],
        );
        let (p, warning) = load("P", &dir.0);
        assert_eq!(warning, None);
        assert_eq!(p.color("window"), hsla(0x010203FF));
        assert_eq!(p.color("panel"), built_in().color("panel"));
    }

    #[test]
    fn a_bad_colour_keeps_the_base_value_and_warns() {
        let dir = Dir::new(
            "bad",
            &[(
                "b.toml",
                "name = \"B\"\nmode = \"dark\"\n[colors]\nwindow = \"#GGGGGG\"\naccent = \"#010203\"\n",
            )],
        );
        let (p, warning) = load("B", &dir.0);
        assert_eq!(p.color("window"), built_in().color("window"));
        assert_eq!(p.color("accent"), hsla(0x010203FF));
        assert!(warning.unwrap().contains("window"));
    }

    #[test]
    fn an_unknown_token_is_reported_and_ignored() {
        let dir = Dir::new(
            "token",
            &[(
                "t.toml",
                "name = \"T\"\nmode = \"dark\"\n[colors]\nbogus = \"#000000\"\n",
            )],
        );
        let (p, warning) = load("T", &dir.0);
        assert_eq!(p.name, "T");
        assert!(warning.unwrap().contains("bogus"));
    }

    #[test]
    fn an_unknown_name_falls_back_to_the_default_and_warns() {
        let (p, warning) = load("No Such Theme", &missing());
        assert_eq!(p.name, DEFAULT);
        assert!(warning.unwrap().contains("No Such Theme"));
    }

    #[test]
    fn a_malformed_file_is_skipped_and_named_in_the_warning() {
        let dir = Dir::new("malformed", &[("broken.toml", "name = [")]);
        let (p, warning) = load("Broken", &dir.0);
        assert_eq!(p.name, DEFAULT);
        assert!(warning.unwrap().contains("broken.toml"));
    }

    #[test]
    fn a_user_file_can_replace_the_built_in() {
        let dir = Dir::new(
            "replace",
            &[(
                "c.toml",
                "name = \"Michi Carbonfox\"\nmode = \"dark\"\n[colors]\nwindow = \"#000001\"\n",
            )],
        );
        let (p, warning) = load(DEFAULT, &dir.0);
        assert_eq!((p.color("window"), warning), (hsla(0x000001FF), None));
    }

    #[test]
    fn an_unreadable_directory_is_not_an_error_for_the_default() {
        assert_eq!(load(DEFAULT, &missing()).1, None);
    }
}
