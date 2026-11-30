use crate::error::Error;
use crate::screen::FONT_16;
use alloc::format;
use buoyant::view::prelude::{Text, View};
use embedded_graphics::pixelcolor::BinaryColor;

#[must_use]
pub fn view(error: &Error) -> impl View<BinaryColor, ()> + use<> {
    Text::new(format!("{error:#}"), &FONT_16)
}
