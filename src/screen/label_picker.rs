use crate::screen::{self, FONT_16};
use buoyant::view::prelude::{HStack, Text, View};
use embedded_graphics::pixelcolor::BinaryColor;

#[derive(Clone, Copy)]
pub enum Mode {
    Add,
    Remove,
}

#[must_use]
pub fn view(label: &str) -> impl View<BinaryColor, ()> {
    HStack::new((
        Text::new("İlaç harfi: ", &FONT_16),
        screen::underlined(Text::new(label, &FONT_16)),
    ))
}
