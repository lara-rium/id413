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

pub fn add(medications: &mut Vec<Medication>, label: &str) -> Result<AddOutcome, Error> {
    if medications
        .iter()
        .any(|existing_medication| existing_medication.label == label)
    {
        Ok(AddOutcome::Duplicate)
    } else {
        medications.push(create(label.to_owned())?);
        Ok(AddOutcome::Added)
    }
}

pub fn create(label: String) -> Result<Medication, Error> {
    let datetime = now()?
        .checked_sub(SignedDuration::days(2))
        .ok_or(Error::InitialMedicationDatetimeUnderflow)?;

    Ok(Medication { datetime, label })
}

#[must_use]
pub fn label(medication: &Medication) -> &str {
    &medication.label
}

fn now() -> Result<OffsetDateTime, Error> {
    let current_timestamp = BUILD_SINCE_EPOCH
        .checked_add(Instant::now().duration_since_epoch())
        .ok_or(Error::CurrentTimestampOverflow)?;

    Ok(
        OffsetDateTime::from_unix_timestamp(current_timestamp.as_secs().try_into()?)?
            .to_offset(OFFSET),
    )
}

pub fn remove(medications: &mut Vec<Medication>, index: usize) -> Result<RemoveOutcome, Error> {
    if index >= medications.len() {
        return Err(Error::MedicationIndexOutOfBounds);
    }

    medications.remove(index);

    if medications.is_empty() {
        Ok(RemoveOutcome::Empty)
    } else {
        Ok(RemoveOutcome::Remaining)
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

    let elapsed_seconds = now()?
        .unix_timestamp()
        .checked_sub(active_medication.datetime.unix_timestamp())
        .ok_or(Error::ElapsedTimeOverflow)?;
    let elapsed_duration = SignedDuration::seconds(elapsed_seconds);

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
    let number_width = u32::try_from(max_digits)?
        .checked_mul(FONT_64.advance('0'))
        .ok_or(Error::NumberWidthOverflow)?;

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
