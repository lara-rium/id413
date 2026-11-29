use crate::error::Error;
use crate::screen::{FONT_16, Screen};
use alloc::format;
use embedded_graphics::geometry::Point;
use embedded_graphics::text::{Alignment, Text};

pub fn draw(error: &Error, screen: &mut Screen) -> Result<(), Error> {
    screen.draw(&Text::with_alignment(
        &format!("{error:#}"),
        Point::new(63, 31),
        FONT_16,
        Alignment::Center,
    ))?;

    Ok(())
}
