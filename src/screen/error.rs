use crate::error::Error;
use crate::screen::Screen;
use alloc::format;
use embedded_graphics::geometry::Point;
use embedded_graphics::pixelcolor::BinaryColor;
use u8g2_fonts::types::{FontColor, HorizontalAlignment, VerticalPosition};

pub fn render(screen: &mut Screen, error: &Error) -> Result<(), Error> {
    screen.before_render();

    screen.font_16_renderer.render_aligned(
        format!("{error:#}").as_str(),
        Point::new(63, 31),
        VerticalPosition::Center,
        HorizontalAlignment::Center,
        FontColor::Transparent(BinaryColor::On),
        &mut screen.ssd1306,
    )?;

    screen.after_render()?;

    Ok(())
}
