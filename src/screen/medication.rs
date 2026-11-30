use crate::MAX_MEDICATIONS;
use crate::error::Error;
use crate::screen::{self, FONT_16, FONT_24};
use alloc::borrow::ToOwned as _;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use buoyant::if_view;
use buoyant::layout::HorizontalAlignment;
use buoyant::view::prelude::{ForEach, Spacer, Text, VStack, View, ViewModifier as _};
use embedded_graphics::pixelcolor::BinaryColor;
use esp_hal::time::{Duration, Instant};
use time::{OffsetDateTime, SignedDuration, UtcOffset};

const BUILD_SINCE_EPOCH: Duration = {
    let Ok(timestamp) = u64::from_str_radix(env!("BUILD_TIMESTAMP"), 10) else {
        panic!();
    };
    Duration::from_secs(timestamp)
};

const OFFSET: UtcOffset = {
    let Ok(offset) = UtcOffset::from_hms(3, 0, 0) else {
        panic!()
    };
    offset
};

pub enum AddOutcome {
    Added,
    Duplicate,
}

pub struct Medication {
    datetime: OffsetDateTime,
    label: String,
}

pub enum RemoveOutcome {
    Empty,
    Remaining,
}

#[must_use]
pub fn add(medications: &mut Vec<Medication>, label: &str) -> AddOutcome {
    if medications
        .iter()
        .any(|existing_medication| existing_medication.label == label)
    {
        AddOutcome::Duplicate
    } else {
        medications.push(create(label.to_owned()));
        AddOutcome::Added
    }
}

#[must_use]
pub fn create(label: String) -> Medication {
    Medication {
        datetime: now().unwrap() - SignedDuration::days(2),
        label,
    }
}

#[must_use]
pub fn label(medication: &Medication) -> &str {
    &medication.label
}

fn now() -> Result<OffsetDateTime, Error> {
    Ok(OffsetDateTime::from_unix_timestamp(
        (BUILD_SINCE_EPOCH + Instant::now().duration_since_epoch())
            .as_secs()
            .try_into()?,
    )?
    .to_offset(OFFSET))
}

#[must_use]
pub fn remove(medications: &mut Vec<Medication>, index: usize) -> RemoveOutcome {
    medications.remove(index);

    if medications.is_empty() {
        RemoveOutcome::Empty
    } else {
        RemoveOutcome::Remaining
    }
}

pub fn update(medication: &mut Medication) -> Result<(), Error> {
    medication.datetime = now()?;
    Ok(())
}

pub fn view(
    medications: &[Medication],
    active_index: usize,
) -> Result<impl View<BinaryColor, ()>, Error> {
    let active_medication = medications
        .get(active_index)
        .ok_or(Error::MedicationIndexOutOfBounds)?;
    let current_time = now()?;
    let since_datetime = current_time - active_medication.datetime;

    let date = match since_datetime.whole_days() {
        0 => String::new(),
        1 => String::from("Dün"),
        days => format!("{days} gün önce"),
    };

    let time = format!(
        "{:02}{}{:02}",
        active_medication.datetime.hour(),
        if current_time.second() % 2 == 0 {
            " "
        } else {
            ":"
        },
        active_medication.datetime.minute()
    );

    let labels = ForEach::<MAX_MEDICATIONS>::new_horizontal(medications, move |medication| {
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
            Text::new(date, &FONT_16).with_precise_bounds()
        }),
        Text::new(time, &FONT_24)
            .with_precise_bounds()
            .flex_infinite_width(HorizontalAlignment::Center),
    ))
    .with_spacing(4)
    .lazy();

    Ok(VStack::new((labels, Spacer::default(), clock)))
}
