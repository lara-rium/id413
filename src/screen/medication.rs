use crate::error::Error;

use crate::input;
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

        if screen.last_rendered.elapsed() < Duration::from_secs(1) {
            return Ok(());
        }

        screen.clear();

        self.draw_label(screen)?;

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

        screen.render()?;

        Ok(())
    }

    fn draw_label(&self, screen: &mut Screen) -> Result<(), Error> {
        let text_advance = screen.draw(&Text::new(&self.label, Point::new(0, 36), FONT_16))?;

        let line = Line::new(text_advance, text_advance - Point::new(0, 10))
            .into_styled(PrimitiveStyle::with_stroke(BinaryColor::On, 1));
        screen.draw(&line)?;

        Ok(())
    }

    pub fn handle_input(&mut self, kind: &input::Kind) -> Result<(), Error> {
        if kind == &input::Kind::Key {
            self.update()?;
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

    fn update(&mut self) -> Result<(), Error> {
        self.datetime = now()?;
        Ok(())
    }
}

fn now() -> Result<OffsetDateTime, Error> {
    Ok(OffsetDateTime::from_unix_timestamp(
        (BUILD_SINCE_EPOCH + Instant::now().duration_since_epoch())
            .as_secs()
            .try_into()?,
    )?
    .to_offset(OFFSET))
}
