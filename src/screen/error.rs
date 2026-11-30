use crate::error::Error;
use crate::screen::{FONT_16, Screen};
use alloc::format;
use buoyant::view::prelude::Text;

pub fn draw(error: &Error, screen: &mut Screen) -> Result<(), Error> {
    let view = Text::new(format!("{error:#}"), &FONT_16);

    screen.draw(view)
}
