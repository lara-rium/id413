use crate::error::Error;
use crate::screen::{self, FONT_16, FONT_16_HEIGHT, Screen};
use embedded_graphics::geometry::{Dimensions as _, Point};
use embedded_graphics::pixelcolor::BinaryColor;
use embedded_graphics::primitives::{Line, Primitive as _, PrimitiveStyle};
use embedded_graphics::text::{Alignment, Baseline, Text, TextStyleBuilder};

#[derive(Clone, Copy, Eq, PartialEq)]
pub enum Item {
    AddMedication,
    RemoveMedication,
}

impl Item {
    const ALL: [Self; 2] = [Self::AddMedication, Self::RemoveMedication];

    const fn label(&self) -> &'static str {
        match self {
            Self::AddMedication => "İlaç ekle",
            Self::RemoveMedication => "İlaç sil",
        }
    }

    #[must_use]
    pub const fn toggle(self) -> Self {
        match self {
            Self::AddMedication => Self::RemoveMedication,
            Self::RemoveMedication => Self::AddMedication,
        }
    }
}

pub fn draw(selected: Item, screen: &mut Screen) -> Result<(), Error> {
    let gap = 24_i32;
    let total_height = i32::try_from(Item::ALL.len())? * (FONT_16_HEIGHT + gap) - gap;

    #[expect(clippy::integer_division)]
    let center_x = screen::WIDTH / 2_i32 - 1_i32;
    #[expect(clippy::integer_division)]
    let mut top = (screen::HEIGHT - total_height) / 2_i32;

    for item in Item::ALL {
        let text = Text::with_text_style(
            item.label(),
            Point::new(center_x, top),
            FONT_16,
            TextStyleBuilder::new()
                .alignment(Alignment::Center)
                .baseline(Baseline::Top)
                .build(),
        );
        screen.draw(&text)?;

        if item == selected {
            let bounding_box = text.bounding_box();
            let line_y = top + FONT_16_HEIGHT + 8_i32;
            let line = Line::new(
                Point::new(bounding_box.top_left.x, line_y),
                Point::new(bounding_box.bottom_right().unwrap().x, line_y),
            )
            .into_styled(PrimitiveStyle::with_stroke(BinaryColor::On, 2));
            screen.draw(&line)?;
        }

        top += FONT_16_HEIGHT + gap;
    }

    Ok(())
}
