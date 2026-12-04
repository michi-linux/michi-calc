//! The icons the interface draws, built into the binary.

use std::sync::OnceLock;

use iced::widget::svg::{self, Handle};
use iced::{Color, Element, Length};

use super::Message;

#[derive(Clone, Copy)]
pub enum Icon {
    Backspace,
    Close,
    Inverse,
    ModeScientific,
    ModeStandard,
}

const ALL: [(Icon, &[u8]); 5] = [
    (Icon::Backspace, include_bytes!("../../assets/icons/backspace.svg")),
    (Icon::Close, include_bytes!("../../assets/icons/close.svg")),
    (Icon::Inverse, include_bytes!("../../assets/icons/inverse.svg")),
    (
        Icon::ModeScientific,
        include_bytes!("../../assets/icons/mode-scientific.svg"),
    ),
    (
        Icon::ModeStandard,
        include_bytes!("../../assets/icons/mode-standard.svg"),
    ),
];

impl Icon {
    /// Built once: iced caches the rasterised icon by the handle's identity.
    fn handle(self) -> Handle {
        static HANDLES: OnceLock<Vec<Handle>> = OnceLock::new();
        HANDLES.get_or_init(|| ALL.iter().map(|&(_, bytes)| Handle::from_memory(bytes)).collect())[self as usize]
            .clone()
    }
}

/// The icon at `size` pixels, in one colour.
pub fn icon(icon: Icon, size: f32, colour: Color) -> Element<'static, Message> {
    svg(icon.handle())
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .style(move |_, _| svg::Style { color: Some(colour) })
        .into()
}

fn svg(handle: Handle) -> svg::Svg<'static> {
    svg::Svg::new(handle)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_is_built_in_and_is_an_svg() {
        for (i, &(icon, bytes)) in ALL.iter().enumerate() {
            assert_eq!(icon as usize, i, "ALL is in the enum's order");
            assert!(std::str::from_utf8(bytes).unwrap().starts_with("<svg"), "icon {i}");
        }
    }
}
