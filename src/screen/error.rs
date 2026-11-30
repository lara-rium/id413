use crate::error::Error;
use crate::screen::{self, FONT_16, Screen};
use alloc::format;
use embedded_graphics::geometry::Point;
use embedded_graphics::text::{Alignment, Text};

pub fn draw(error: &Error, screen: &mut Screen) -> Result<(), Error> {
    screen.draw(&Text::with_alignment(
        &format!("{error:#}"),
        #[expect(clippy::integer_division)]
        Point::new((screen::WIDTH / 2) - 1, (screen::HEIGHT / 2) - 1),
        FONT_16,
        Alignment::Center,
    ))?;

    Ok(())
}
