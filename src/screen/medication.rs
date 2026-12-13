use crate::MAX_MEDICATIONS;
use crate::error::Error;
use crate::screen::{self, COLOR_DIM, FONT_32, FONT_64};
use alloc::borrow::ToOwned as _;
use alloc::string::{String, ToString as _};
use alloc::vec::Vec;
use buoyant::font::FontMetrics as _;
use buoyant::if_view;
use buoyant::layout::{HorizontalAlignment, VerticalAlignment};
use buoyant::view::prelude::{
    Edges, ForEach, HStack, Spacer, Text, VStack, View, ViewModifier as _,
};
use embedded_graphics::pixelcolor::Rgb565;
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

fn unit_row(amount: String, unit: &'static str, number_width: u32) -> impl View<Rgb565, ()> {
    HStack::new((
        Text::new(amount, &FONT_64)
            .frame()
            .with_width(number_width)
            .with_horizontal_alignment(HorizontalAlignment::Trailing),
        Text::new(unit, &FONT_32)
            .with_precise_bounds()
            .foreground_color(COLOR_DIM),
    ))
    .with_alignment(VerticalAlignment::Bottom)
    .with_spacing(12)
}

pub fn update(medication: &mut Medication) -> Result<(), Error> {
    medication.datetime = now()?;
    Ok(())
}

pub fn view(
    medications: &[Medication],
    active_index: usize,
) -> Result<impl View<Rgb565, ()>, Error> {
    let active_medication = medications
        .get(active_index)
        .ok_or(Error::MedicationIndexOutOfBounds)?;
    let elapsed_duration = now()? - active_medication.datetime;

    let ((primary_amount, primary_unit), (secondary_amount, secondary_unit)) =
        if elapsed_duration.whole_days() > 0 {
            (
                (elapsed_duration.whole_days(), "gün"),
                (elapsed_duration.whole_hours().rem_euclid(24), "saat önce"),
            )
        } else if elapsed_duration.whole_hours() > 0 {
            (
                (elapsed_duration.whole_hours(), "saat"),
                (
                    elapsed_duration.whole_minutes().rem_euclid(60),
                    "dakika önce",
                ),
            )
        } else {
            (
                (elapsed_duration.whole_minutes(), "dakika"),
                (
                    elapsed_duration.whole_seconds().rem_euclid(60),
                    "saniye önce",
                ),
            )
        };

    let primary_text = primary_amount.to_string();
    let secondary_text = secondary_amount.to_string();
    let max_digits = primary_text.len().max(secondary_text.len());
    let number_width = u32::try_from(max_digits)? * FONT_64.advance('0');

    let labels = ForEach::<MAX_MEDICATIONS>::new_horizontal(medications, move |medication| {
        let label = Text::new(&medication.label, &FONT_32);
        let is_active = medication.label == active_medication.label;

        if_view!((is_active) {
            screen::underlined(label)
        } else {
            label.foreground_color(COLOR_DIM)
        })
    })
    .with_spacing(8);

    let rows = VStack::new((
        unit_row(primary_text, primary_unit, number_width),
        unit_row(secondary_text, secondary_unit, number_width),
    ))
    .with_alignment(HorizontalAlignment::Leading)
    .with_spacing(32);

    Ok(VStack::new((labels, Spacer::default(), rows)).padding(Edges::Vertical, 8))
}
