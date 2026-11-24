use crate::display::Text;
use crate::error::Error;
use alloc::borrow::ToOwned as _;
use alloc::format;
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

pub struct Clock {
    datetime: OffsetDateTime,
    previous_datetime: OffsetDateTime,
}

impl Clock {
    pub fn new() -> Self {
        let now = now().unwrap();

        Self {
            datetime: now,
            previous_datetime: now,
        }
    }

    pub fn text(&self) -> Result<Text, Error> {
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

        Ok(Text {
            small: date.to_owned(),
            large: time,
        })
    }

    pub const fn undo(&mut self) {
        self.datetime = self.previous_datetime;
    }

    pub fn update(&mut self) -> Result<(), Error> {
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
