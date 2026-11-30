use crate::MAX_MEDICATIONS;
use crate::error::Error;
use crate::screen::{self, FONT_16, FONT_24, Screen};
use alloc::format;
use alloc::string::String;
use buoyant::if_view;
use buoyant::layout::HorizontalAlignment;
use buoyant::view::prelude::{ForEach, Spacer, Text, VStack, ViewModifier as _};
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
}

impl Medication {
    #[must_use]
    pub fn new(label: String) -> Self {
        let now = now().unwrap();

        Self {
            label,
            datetime: now - SignedDuration::days(2),
        }
    }

    pub fn update(&mut self) -> Result<(), Error> {
        self.datetime = now()?;
        Ok(())
    }
}

pub fn draw(
    medications: &[Medication],
    active_index: usize,
    screen: &mut Screen,
) -> Result<(), Error> {
    let active_medication = medications
        .get(active_index)
        .ok_or(Error::MedicationIndexOutOfBounds)?;
    let now = now()?;
    let since_datetime = now - active_medication.datetime;

    let date = match since_datetime.whole_days() {
        0 => String::new(),
        1 => String::from("Dün"),
        days => format!("{days} gün önce"),
    };

    let time = format!(
        "{:02}{}{:02}",
        active_medication.datetime.hour(),
        if now.second() % 2 == 0 { " " } else { ":" },
        active_medication.datetime.minute()
    );

    let labels = ForEach::<MAX_MEDICATIONS>::new_horizontal(medications, |medication| {
        let label = Text::new(&medication.label, &FONT_16);
        let is_active = medication.label == active_medication.label;

        if_view!((is_active) {
            screen::underlined(label)
        } else {
            label
        })
    })
    .with_spacing(8);

    let clock = VStack::new((
        if_view!((!date.is_empty()) {
            Text::new(&date, &FONT_16).with_precise_bounds()
        }),
        Text::new(&time, &FONT_24)
            .with_precise_bounds()
            .flex_infinite_width(HorizontalAlignment::Center),
    ))
    .with_spacing(4)
    .lazy();

    let view = VStack::new((labels, Spacer::default(), clock));

    screen.draw(view)
}

fn now() -> Result<OffsetDateTime, Error> {
    Ok(OffsetDateTime::from_unix_timestamp(
        (BUILD_SINCE_EPOCH + Instant::now().duration_since_epoch())
            .as_secs()
            .try_into()?,
    )?
    .to_offset(OFFSET))
}
