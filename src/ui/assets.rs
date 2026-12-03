//! The icons the interface draws, built into the binary.

use std::borrow::Cow;

use gpui::{AssetSource, Result, SharedString};

pub const BACKSPACE: &str = "icons/backspace.svg";

pub const MODE_STANDARD: &str = "icons/mode-standard.svg";
pub const MODE_SCIENTIFIC: &str = "icons/mode-scientific.svg";

pub const INVERSE: &str = "icons/inverse.svg";

pub const CLOSE: &str = "icons/close.svg";

const CLOSE_SVG: &[u8] = include_bytes!("../../assets/icons/close.svg");
const INVERSE_SVG: &[u8] = include_bytes!("../../assets/icons/inverse.svg");
const MODE_STANDARD_SVG: &[u8] = include_bytes!("../../assets/icons/mode-standard.svg");
const MODE_SCIENTIFIC_SVG: &[u8] = include_bytes!("../../assets/icons/mode-scientific.svg");
const BACKSPACE_SVG: &[u8] = include_bytes!("../../assets/icons/backspace.svg");

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        Ok(match path {
            BACKSPACE => Some(Cow::Borrowed(BACKSPACE_SVG)),
            CLOSE => Some(Cow::Borrowed(CLOSE_SVG)),
            INVERSE => Some(Cow::Borrowed(INVERSE_SVG)),
            MODE_STANDARD => Some(Cow::Borrowed(MODE_STANDARD_SVG)),
            MODE_SCIENTIFIC => Some(Cow::Borrowed(MODE_SCIENTIFIC_SVG)),
            _ => None,
        })
    }

    // Nothing browses the icons, so there is nothing to list.
    fn list(&self, _path: &str) -> Result<Vec<SharedString>> {
        Ok(Vec::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_backspace_icon_is_built_in_and_is_an_svg() {
        let bytes = Assets.load(BACKSPACE).unwrap().expect("built in");
        assert!(std::str::from_utf8(&bytes).unwrap().starts_with("<svg"));
    }

    #[test]
    fn the_mode_icons_are_built_in() {
        for path in [MODE_STANDARD, MODE_SCIENTIFIC, INVERSE, CLOSE] {
            assert!(Assets.load(path).unwrap().is_some(), "{path}");
        }
    }

    #[test]
    fn an_unknown_path_is_not_an_error() {
        assert!(Assets.load("icons/nothing.svg").unwrap().is_none());
    }
}
