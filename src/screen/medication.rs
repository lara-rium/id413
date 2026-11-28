use crate::error::Error;

use crate::input;
use crate::screen::Screen;
use alloc::format;
use embedded_graphics::geometry::Point;
use embedded_graphics::pixelcolor::BinaryColor;
use esp_hal::time::{Duration, Instant};
use time::{OffsetDateTime, UtcOffset};
use u8g2_fonts::types::{FontColor, HorizontalAlignment, VerticalPosition};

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
    label: char,
    previous_datetime: OffsetDateTime,
}

impl Medication {
    pub fn handle_input(&mut self, kind: &input::Kind) -> Result<(), Error> {
        if kind == &input::Kind::Key {
            self.update()?;
        }

        Ok(())
    }

    #[must_use]
    pub fn new(label: char) -> Self {
        let now = now().unwrap();

        Self {
            label,
            datetime: now,
            previous_datetime: now,
        }
    }

    pub fn render(&self, screen: &mut Screen) -> Result<(), Error> {
        let now = now()?;
        let since_datetime = now - self.datetime;

        if screen.last_rendered.elapsed() < Duration::from_secs(1) {
            return Ok(());
        }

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

        screen.before_render();

        if date.is_empty() {
            screen.font_32_renderer.render_aligned(
                time.as_str(),
                Point::new(63, 31),
                VerticalPosition::Center,
                HorizontalAlignment::Center,
                FontColor::Transparent(BinaryColor::On),
                &mut screen.ssd1306,
            )?;
        } else {
            screen.font_16_renderer.render_aligned(
                date,
                Point::new(63, 0),
                VerticalPosition::Top,
                HorizontalAlignment::Center,
                FontColor::Transparent(BinaryColor::On),
                &mut screen.ssd1306,
            )?;

            screen.font_32_renderer.render_aligned(
                time.as_str(),
                Point::new(63, 63),
                VerticalPosition::Bottom,
                HorizontalAlignment::Center,
                FontColor::Transparent(BinaryColor::On),
                &mut screen.ssd1306,
            )?;
        }

        screen.after_render()?;

        Ok(())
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
