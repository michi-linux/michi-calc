//! Settings from `config.toml` in the config directory.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::engine::{Angle, Mode};
use crate::theme;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub theme: String,
    pub mode: Mode,
    pub digit_grouping: bool,
    pub angle_unit: Angle,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            theme: theme::DEFAULT.into(),
            mode: Mode::Standard,
            digit_grouping: true,
            angle_unit: Angle::Degrees,
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Raw {
    theme: Option<String>,
    mode: Option<Mode>,
    digit_grouping: Option<bool>,
    angle_unit: Option<Angle>,
}

/// `$XDG_CONFIG_HOME/michi-calc`, or `~/.config/michi-calc`.
pub fn config_dir() -> PathBuf {
    dir_from(std::env::var_os("XDG_CONFIG_HOME"), std::env::var_os("HOME"))
}

/// XDG says to ignore a `XDG_CONFIG_HOME` that is empty or not an absolute path.
fn dir_from(xdg: Option<OsString>, home: Option<OsString>) -> PathBuf {
    let base = xdg
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| PathBuf::from(home.unwrap_or_default()).join(".config"));
    base.join("michi-calc")
}

/// The settings, plus a warning to show when the file could not be used.
pub fn load() -> (Config, Option<String>) {
    load_from(&config_dir().join("config.toml"))
}

fn load_from(path: &Path) -> (Config, Option<String>) {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return (Config::default(), None),
        Err(e) => return (Config::default(), Some(format!("{}: {e}", path.display()))),
    };
    match toml::from_str::<Raw>(&text) {
        Ok(raw) => {
            let d = Config::default();
            let config = Config {
                theme: raw.theme.unwrap_or(d.theme),
                mode: raw.mode.unwrap_or(d.mode),
                digit_grouping: raw.digit_grouping.unwrap_or(d.digit_grouping),
                angle_unit: raw.angle_unit.unwrap_or(d.angle_unit),
            };
            (config, None)
        }
        Err(e) => (Config::default(), Some(format!("{}: {}", path.display(), e.message()))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(tag: &str, text: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("michi-calc-config-{}-{tag}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.toml");
        std::fs::write(&path, text).unwrap();
        path
    }

    fn defaults() -> Config {
        Config::default()
    }

    #[test]
    fn the_defaults() {
        let c = defaults();
        assert_eq!(
            (c.theme.as_str(), c.mode, c.digit_grouping, c.angle_unit),
            ("Michi Carbonfox", Mode::Standard, true, Angle::Degrees)
        );
    }

    #[test]
    fn a_missing_file_gives_the_defaults_without_a_warning() {
        let path = std::env::temp_dir().join("michi-calc-no-such-config.toml");
        assert_eq!(load_from(&path), (defaults(), None));
    }

    #[test]
    fn a_full_file_is_read() {
        let path = file(
            "full",
            "theme = \"Mine\"\nmode = \"scientific\"\ndigit_grouping = false\nangle_unit = \"radians\"\n",
        );
        let want = Config {
            theme: "Mine".into(),
            mode: Mode::Scientific,
            digit_grouping: false,
            angle_unit: Angle::Radians,
        };
        assert_eq!(load_from(&path), (want, None));
    }

    #[test]
    fn a_partial_file_keeps_the_defaults_for_the_rest() {
        let path = file("partial", "mode = \"scientific\"\n");
        let want = Config {
            mode: Mode::Scientific,
            ..defaults()
        };
        assert_eq!(load_from(&path), (want, None));
    }

    #[test]
    fn an_empty_file_is_valid_and_gives_the_defaults() {
        assert_eq!(load_from(&file("empty", "")), (defaults(), None));
    }

    #[test]
    fn a_malformed_file_gives_the_defaults_and_a_warning() {
        let (c, warning) = load_from(&file("malformed", "mode = [\n"));
        assert_eq!(c, defaults());
        assert!(warning.unwrap().contains("config.toml"));
    }

    #[test]
    fn an_unknown_value_gives_the_defaults_and_a_warning() {
        let (c, warning) = load_from(&file("unknown", "mode = \"programmer\"\n"));
        assert_eq!(c, defaults());
        assert!(warning.is_some());
        let (c, warning) = load_from(&file("angle", "angle_unit = \"turns\"\n"));
        assert_eq!((c, warning.is_some()), (defaults(), true));
    }

    #[test]
    fn an_unreadable_path_gives_the_defaults_and_a_warning() {
        let dir = std::env::temp_dir().join(format!("michi-calc-config-{}-dir", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (c, warning) = load_from(&dir);
        assert_eq!(c, defaults());
        assert!(warning.is_some());
    }

    #[test]
    fn the_directory_follows_xdg_then_home() {
        let some = |s: &str| Some(OsString::from(s));
        assert_eq!(dir_from(some("/x"), some("/h")), PathBuf::from("/x/michi-calc"));
        assert_eq!(dir_from(None, some("/h")), PathBuf::from("/h/.config/michi-calc"));
        assert_eq!(dir_from(some(""), some("/h")), PathBuf::from("/h/.config/michi-calc"));
        assert_eq!(
            dir_from(some("relative"), some("/h")),
            PathBuf::from("/h/.config/michi-calc")
        );
    }

    #[test]
    fn a_misspelled_key_gives_the_defaults_and_a_warning() {
        let (c, warning) = load_from(&file("typo", "digit_groupng = false\n"));
        assert_eq!(c, defaults());
        assert!(warning.unwrap().contains("digit_groupng"));
    }
}
