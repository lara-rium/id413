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

const INITIAL_ELAPSED: Duration = Duration::from_hours(48);

pub enum AddOutcome {
    Added,
    Duplicate,
}

pub struct Medication {
    label: String,
    timestamp: Duration,
}

pub enum RemoveOutcome {
    Empty,
    Remaining,
}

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

fn create(label: String) -> Medication {
    Medication {
        label,
        timestamp: Instant::now().duration_since_epoch(),
    }
}

#[must_use]
pub fn label(medication: &Medication) -> &str {
    &medication.label
}

fn now() -> Result<Duration, Error> {
    Instant::now()
        .duration_since_epoch()
        .checked_add(INITIAL_ELAPSED)
        .ok_or(Error::CurrentTimestampOverflow)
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
    medication.timestamp = now()?;
    Ok(())
}

pub fn view(
    medications: &[Medication],
    active_index: usize,
) -> Result<impl View<Rgb565, ()>, Error> {
    let active_medication = medications
        .get(active_index)
        .ok_or(Error::MedicationIndexOutOfBounds)?;

    let elapsed = now()?
        .checked_sub(active_medication.timestamp)
        .ok_or(Error::ElapsedTimeOverflow)?;

    let total_hours = elapsed.as_hours();
    let days = total_hours.div_euclid(24);

    let ((primary_amount, primary_unit), (secondary_amount, secondary_unit)) = if days > 0 {
        ((days, "gün"), (total_hours % 24, "saat önce"))
    } else if total_hours > 0 {
        (
            (total_hours, "saat"),
            (elapsed.as_minutes() % 60, "dakika önce"),
        )
    } else {
        (
            (elapsed.as_minutes(), "dakika"),
            (elapsed.as_secs() % 60, "saniye önce"),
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
