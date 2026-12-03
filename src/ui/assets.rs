//! The icons the interface draws, built into the binary.

use std::borrow::Cow;

use gpui::{AssetSource, Result, SharedString};

pub const BACKSPACE: &str = "icons/backspace.svg";

const BACKSPACE_SVG: &[u8] = include_bytes!("../../assets/icons/backspace.svg");

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        Ok((path == BACKSPACE).then_some(Cow::Borrowed(BACKSPACE_SVG)))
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
    fn an_unknown_path_is_not_an_error() {
        assert!(Assets.load("icons/nothing.svg").unwrap().is_none());
    }
}
