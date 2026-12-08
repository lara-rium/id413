use crate::error::Error;
use crate::screen::FONT_16;
use alloc::format;
use buoyant::view::prelude::{Text, View};
use embedded_graphics::pixelcolor::Rgb565;

#[must_use]
pub fn view(error: &Error) -> impl View<Rgb565, ()> + use<> {
    Text::new(format!("{error:#}"), &FONT_16)
}
