use crate::screen::{self, COLOR_DIM, FONT_32};
use buoyant::view::prelude::{HStack, Text, View, ViewModifier as _};
use embedded_graphics::pixelcolor::Rgb565;

#[derive(Clone, Copy)]
pub enum Mode {
    Add,
    Remove,
}

#[must_use]
pub fn view(label: &str) -> impl View<Rgb565, ()> {
    HStack::new((
        Text::new("İlaç harfi: ", &FONT_32).foreground_color(COLOR_DIM),
        screen::underlined(Text::new(label, &FONT_32)),
    ))
}
