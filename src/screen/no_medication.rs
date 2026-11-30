use crate::screen;
use buoyant::view::prelude::View;
use embedded_graphics::pixelcolor::BinaryColor;

#[must_use]
pub fn view() -> impl View<BinaryColor, ()> {
    screen::message_view("İlaç eklemek için tuşa basılı tutun.")
}
