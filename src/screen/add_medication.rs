use crate::error::Error;
use crate::screen::{self, FONT_16, FONT_16_WIDTH, Screen};
use alloc::format;
use embedded_graphics::geometry::Point;
use embedded_graphics::pixelcolor::BinaryColor;
use embedded_graphics::primitives::{Line, Primitive as _, PrimitiveStyle};
use embedded_graphics::text::{Alignment, Baseline, Text, TextStyleBuilder};

pub const ALPHABET: [char; 29] = [
    'A', 'B', 'C', 'Ç', 'D', 'E', 'F', 'G', 'Ğ', 'H', 'I', 'İ', 'J', 'K', 'L', 'M', 'N', 'O', 'Ö',
    'P', 'R', 'S', 'Ş', 'T', 'U', 'Ü', 'V', 'Y', 'Z',
];

pub fn draw(letter_index: usize, screen: &mut Screen) -> Result<(), Error> {
    #[expect(clippy::integer_division, clippy::indexing_slicing)]
    let text_advance = screen.draw(&Text::with_text_style(
        &format!("İlaç harfi: {}", ALPHABET[letter_index]),
        Point::new(
            screen::WIDTH / 2_i32 - 1_i32,
            screen::HEIGHT / 2_i32 - 1_i32,
        ),
        FONT_16,
        TextStyleBuilder::new()
            .alignment(Alignment::Center)
            .baseline(Baseline::Middle)
            .build(),
    ))?;

    let line_y = text_advance.y + 10_i32;
    let line = Line::new(
        Point::new(text_advance.x - FONT_16_WIDTH, line_y),
        Point::new(text_advance.x - 1_i32, line_y),
    )
    .into_styled(PrimitiveStyle::with_stroke(BinaryColor::On, 2));
    screen.draw(&line)?;

    Ok(())
}
