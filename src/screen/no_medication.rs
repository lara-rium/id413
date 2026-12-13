use crate::screen;
use buoyant::view::prelude::View;
use embedded_graphics::pixelcolor::Rgb565;

#[must_use]
pub fn view() -> impl View<Rgb565, ()> {
    screen::message_view("Dosett\n\nMerhaba.\nİlaç eklemek için tuşa basılı tutun.")
}
