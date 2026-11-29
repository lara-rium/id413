use crate::error::Error;

use crate::screen::{FONT_16, FONT_24, Screen};
use alloc::format;
use alloc::string::String;
use embedded_graphics::geometry::{Dimensions as _, Point};
use embedded_graphics::pixelcolor::BinaryColor;
use embedded_graphics::primitives::{Line, Primitive as _, PrimitiveStyle};
use embedded_graphics::text::{Alignment, Baseline, Text, TextStyleBuilder};
use esp_hal::time::{Duration, Instant};
use time::{OffsetDateTime, UtcOffset};

const OFFSET: UtcOffset = {
    let Ok(offset) = UtcOffset::from_hms(3, 0, 0) else {
        panic!()
    };
    offset
};

const BUILD_SINCE_EPOCH: Duration = {
    let Ok(timestamp) = u64::from_str_radix(env!("BUILD_TIMESTAMP"), 10) else {
        panic!();
    };
    Duration::from_secs(timestamp)
};

pub struct Medication {
    datetime: OffsetDateTime,
    label: String,
    previous_datetime: OffsetDateTime,
}

impl Medication {
    pub fn draw(&self, screen: &mut Screen) -> Result<(), Error> {
        let now = now()?;
        let since_datetime = now - self.datetime;

        let date = match since_datetime.whole_days() {
            0 => "",
            1 => "Dün",
            days => &format!("{days} gün önce"),
        };

        let time = format!(
            "{:02}{}{:02}",
            self.datetime.hour(),
            if now.second() % 2 == 0 { " " } else { ":" },
            self.datetime.minute()
        );

        let time_text = Text::with_text_style(
            &time,
            Point::new(127, 31),
            FONT_24,
            TextStyleBuilder::new()
                .alignment(Alignment::Right)
                .baseline(Baseline::Middle)
                .build(),
        );
        screen.draw(&time_text)?;

        if !date.is_empty() {
            let time_bounding_box = time_text.bounding_box();
            let mut date_text = Text::with_text_style(
                date,
                Point::new(time_bounding_box.center().x, 0),
                FONT_16,
                TextStyleBuilder::new()
                    .alignment(Alignment::Center)
                    .baseline(Baseline::Top)
                    .build(),
            );

            let overflow = date_text.bounding_box().bottom_right().unwrap().x
                - time_bounding_box.bottom_right().unwrap().x;

            if overflow.is_positive() {
                date_text.position.x -= overflow;
            }

            screen.draw(&date_text)?;
        }

        Ok(())
    }

    #[must_use]
    pub fn new(label: String) -> Self {
        let now = now().unwrap();

        Self {
            label,
            datetime: now,
            previous_datetime: now,
        }
    }

    pub const fn undo(&mut self) {
        self.datetime = self.previous_datetime;
    }

    pub fn update(&mut self) -> Result<(), Error> {
        self.datetime = now()?;
        Ok(())
    }
}

pub fn draw_labels(
    medications: &[Medication],
    active_index: usize,
    screen: &mut Screen,
) -> Result<(), Error> {
    let label_count = medications.len();
    let glyph_height = 11;
    let gap = 6;
    let total_height = label_count * (glyph_height + gap) - gap;
    #[expect(clippy::integer_division)]
    let start_top = (64 - total_height) / 2;

    for (index, medication) in medications.iter().enumerate() {
        let top = start_top + index * (glyph_height + gap);
        let label_text = Text::with_baseline(
            &medication.label,
            Point::new(0, i32::try_from(top)?),
            FONT_16,
            Baseline::Top,
        );
        let text_advance = screen.draw(&label_text)?;

        if index == active_index {
            let bounding_box = label_text.bounding_box();
            let line = Line::new(
                Point::new(text_advance.x, bounding_box.top_left.y),
                Point::new(text_advance.x, bounding_box.bottom_right().unwrap().y),
            )
            .into_styled(PrimitiveStyle::with_stroke(BinaryColor::On, 1));
            screen.draw(&line)?;
        }
    }

    Ok(())
}

fn now() -> Result<OffsetDateTime, Error> {
    Ok(OffsetDateTime::from_unix_timestamp(
        (BUILD_SINCE_EPOCH + Instant::now().duration_since_epoch())
            .as_secs()
            .try_into()?,
    )?
    .to_offset(OFFSET))
}
