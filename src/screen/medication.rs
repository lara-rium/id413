use crate::error::Error;

use crate::screen::{self, FONT_16, FONT_16_HEIGHT, FONT_16_WIDTH, FONT_24, Screen};
use alloc::format;
use alloc::string::String;
use embedded_graphics::geometry::{Dimensions as _, Point};
use embedded_graphics::pixelcolor::BinaryColor;
use embedded_graphics::primitives::{Line, Primitive as _, PrimitiveStyle};
use embedded_graphics::text::{Alignment, Baseline, Text, TextStyleBuilder};
use esp_hal::time::{Duration, Instant};
use time::{OffsetDateTime, SignedDuration, UtcOffset};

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

        #[expect(clippy::integer_division)]
        let center_x = (screen::WIDTH - 1_i32) / 2_i32;

        let time_text = Text::with_text_style(
            &time,
            Point::new(center_x, screen::HEIGHT - 1),
            FONT_24,
            TextStyleBuilder::new()
                .alignment(Alignment::Center)
                .baseline(Baseline::Bottom)
                .build(),
        );
        screen.draw(&time_text)?;

        if !date.is_empty() {
            let date_text = Text::with_text_style(
                date,
                Point::new(center_x, time_text.bounding_box().top_left.y - 4),
                FONT_16,
                TextStyleBuilder::new()
                    .alignment(Alignment::Center)
                    .baseline(Baseline::Bottom)
                    .build(),
            );
            screen.draw(&date_text)?;
        }

        Ok(())
    }

    #[must_use]
    pub fn new(label: String) -> Self {
        let now = now().unwrap();

        Self {
            label,
            datetime: now - SignedDuration::days(2),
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
    let gap = 8_i32;
    #[expect(clippy::integer_division)]
    let line_extend = gap / 3_i32;
    let line_y = FONT_16_HEIGHT + 4_i32;

    let total_width = i32::try_from(medications.len())? * (FONT_16_WIDTH + gap) - gap;
    #[expect(clippy::integer_division)]
    let mut left = (screen::WIDTH - total_width) / 2_i32;

    for (index, medication) in medications.iter().enumerate() {
        let text_advance = screen.draw(&Text::with_baseline(
            &medication.label,
            Point::new(left, 0),
            FONT_16,
            Baseline::Top,
        ))?;

        if index == active_index {
            let line = Line::new(
                Point::new(left - line_extend, line_y),
                Point::new(text_advance.x - 1 + line_extend, line_y),
            )
            .into_styled(PrimitiveStyle::with_stroke(BinaryColor::On, 2));
            screen.draw(&line)?;
        }

        left = text_advance.x + gap;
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
