// TODO: avoid unwraps
// TODO: reserve some battery for timekeeping etc
// TODO: implement sleep
// TODO: add battery low indicator
// TODO: last review

#![no_std]
#![no_main]

mod error;
mod input;
pub mod screen;

extern crate alloc;

use crate::error::Error;
use crate::input::Inputs;
use crate::screen::medication::Medication;
use crate::screen::{Screen, add_medication, label_picker, medication, menu};
use alloc::borrow::ToOwned as _;
use alloc::vec;
use alloc::vec::Vec;
use buoyant::view::prelude::EmptyView;
use core::panic::PanicInfo;
use esp_hal::clock::CpuClock;
use esp_hal::i2c;
use esp_hal::i2c::master::I2c;
use rtt_target::rprintln;

esp_bootloader_esp_idf::esp_app_desc!();

pub const MAX_MEDICATIONS: usize = 8;

struct App {
    active_medication: usize,
    inputs: Inputs,
    medications: Vec<Medication>,
    screen: Screen,
    screen_kind: screen::Kind,
}

fn cycle_index(index: usize, length: usize, input: input::Kind) -> Result<usize, Error> {
    let offset = if input == input::Kind::Left { -1 } else { 1 };

    Ok((index + length)
        .checked_add_signed(offset)
        .ok_or(Error::IndexOverflow)?
        % length)
}

fn handle_input(app: &mut App) -> Result<(), Error> {
    let input = input::read(&mut app.inputs);

    if input == input::Kind::None {
        return Ok(());
    }

    if !screen::is_awake(&app.screen) {
        return screen::wake(&mut app.screen);
    }

    screen::record_interaction(&mut app.screen);
    screen::request_redraw(&mut app.screen);

    match app.screen_kind {
        screen::Kind::Medication => handle_medication_input(app, input)?,
        screen::Kind::Menu(selected) => {
            handle_menu_input(app, selected, app.medications.len(), input);
        }
        screen::Kind::LabelPicker(mode, index) => {
            handle_label_picker_input(app, mode, index, input)?;
        }
        screen::Kind::AddMedicationDuplicate(letter_index) => match input {
            input::Kind::Key => {
                app.screen_kind = screen::Kind::LabelPicker(label_picker::Mode::Add, letter_index);
            }
            input::Kind::KeyHold => {
                app.screen_kind = screen::Kind::Medication;
            }
            input::Kind::Left | input::Kind::Right | input::Kind::None => {}
        },
        screen::Kind::AddMedicationFull => match input {
            input::Kind::Key => {
                app.screen_kind = screen::Kind::Menu(menu::Item::RemoveMedication);
            }
            input::Kind::KeyHold => {
                app.screen_kind = screen::Kind::Medication;
            }
            input::Kind::Left | input::Kind::Right | input::Kind::None => {}
        },
        screen::Kind::NoMedications => {}
    }

    Ok(())
}

fn handle_label_picker_input(
    app: &mut App,
    mode: label_picker::Mode,
    index: u8,
    input: input::Kind,
) -> Result<(), Error> {
    match input {
        input::Kind::Left | input::Kind::Right => {
            let length = match mode {
                label_picker::Mode::Add => add_medication::ALPHABET.len(),
                label_picker::Mode::Remove => app.medications.len(),
            };

            let next_index = cycle_index(usize::from(index), length, input)?;
            app.screen_kind = screen::Kind::LabelPicker(mode, u8::try_from(next_index)?);
        }
        input::Kind::Key => match mode {
            label_picker::Mode::Add => {
                #[expect(clippy::indexing_slicing)]
                let label = add_medication::ALPHABET[usize::from(index)];

                match medication::add(&mut app.medications, label) {
                    medication::AddOutcome::Added => {
                        app.active_medication = app.medications.len() - 1;
                        app.screen_kind = screen::Kind::Medication;
                    }
                    medication::AddOutcome::Duplicate => {
                        app.screen_kind = screen::Kind::AddMedicationDuplicate(index);
                    }
                }
            }
            label_picker::Mode::Remove => {
                match medication::remove(&mut app.medications, usize::from(index)) {
                    medication::RemoveOutcome::Remaining => {
                        app.active_medication = 0;
                        app.screen_kind = screen::Kind::Medication;
                    }
                    medication::RemoveOutcome::Empty => {
                        app.screen_kind = screen::Kind::NoMedications;
                    }
                }
            }
        },
        input::Kind::KeyHold => {
            app.screen_kind = screen::Kind::Medication;
        }
        input::Kind::None => {}
    }

    Ok(())
}

fn handle_medication_input(app: &mut App, input: input::Kind) -> Result<(), Error> {
    match input {
        input::Kind::Left | input::Kind::Right => {
            app.active_medication =
                cycle_index(app.active_medication, app.medications.len(), input)?;
        }
        input::Kind::Key => {
            let active_medication = app
                .medications
                .get_mut(app.active_medication)
                .ok_or(Error::MedicationIndexOutOfBounds)?;
            medication::update(active_medication)?;
        }
        input::Kind::KeyHold => {
            app.screen_kind = screen::Kind::Menu(menu::Item::AddMedication);
        }
        input::Kind::None => {}
    }

    Ok(())
}

fn init() -> App {
    let peripherals = esp_hal::init(esp_hal::Config::default().with_cpu_clock(CpuClock::max()));

    App {
        active_medication: 0,
        inputs: input::init(peripherals.GPIO4, peripherals.GPIO1, peripherals.GPIO3),
        medications: vec![
            medication::create("A".to_owned()),
            medication::create("B".to_owned()),
            medication::create("C".to_owned()),
            medication::create("D".to_owned()),
            medication::create("E".to_owned()),
            medication::create("F".to_owned()),
            medication::create("G".to_owned()),
        ],
        screen: screen::init(
            I2c::new(peripherals.I2C0, i2c::master::Config::default())
                .unwrap()
                .with_scl(peripherals.GPIO6)
                .with_sda(peripherals.GPIO7),
        ),
        screen_kind: screen::Kind::Medication,
    }
}

const fn handle_menu_input(
    app: &mut App,
    selected: menu::Item,
    medication_count: usize,
    input: input::Kind,
) {
    match input {
        input::Kind::Left | input::Kind::Right => {
            app.screen_kind = screen::Kind::Menu(menu::toggle(selected));
        }
        input::Kind::Key => match selected {
            menu::Item::AddMedication => {
                if medication_count < MAX_MEDICATIONS {
                    app.screen_kind = screen::Kind::LabelPicker(label_picker::Mode::Add, 0);
                } else {
                    app.screen_kind = screen::Kind::AddMedicationFull;
                }
            }
            menu::Item::RemoveMedication => {
                app.screen_kind = screen::Kind::LabelPicker(label_picker::Mode::Remove, 0);
            }
        },
        input::Kind::KeyHold => app.screen_kind = screen::Kind::Medication,
        input::Kind::None => app.screen_kind = screen::Kind::Menu(selected),
    }
}

fn render(app: &mut App) -> Result<(), Error> {
    if !screen::should_render(&app.screen) {
        return Ok(());
    }

    match app.screen_kind {
        screen::Kind::Medication => {
            let view = medication::view(&app.medications, app.active_medication)?;
            screen::render(&mut app.screen, view)
        }
        screen::Kind::Menu(selected) => screen::render(&mut app.screen, menu::view(selected)),
        screen::Kind::LabelPicker(mode, index) => {
            let label = match mode {
                label_picker::Mode::Add =>
                {
                    #[expect(clippy::indexing_slicing)]
                    add_medication::ALPHABET[usize::from(index)]
                }
                label_picker::Mode::Remove => {
                    let selected_medication = app
                        .medications
                        .get(usize::from(index))
                        .ok_or(Error::MedicationIndexOutOfBounds)?;

                    medication::label(selected_medication)
                }
            };

            screen::render(&mut app.screen, label_picker::view(label))
        }
        screen::Kind::AddMedicationDuplicate(_) => {
            screen::render(&mut app.screen, add_medication::duplicate_label_view())
        }
        screen::Kind::AddMedicationFull => {
            screen::render(&mut app.screen, add_medication::medications_full_view())
        }
        screen::Kind::NoMedications => screen::render(&mut app.screen, EmptyView),
    }
}

fn run_iteration(app: &mut App) -> Result<(), Error> {
    handle_input(app)?;
    screen::tick(&mut app.screen)?;
    render(app)
}

#[panic_handler]
fn panic(panic_info: &PanicInfo<'_>) -> ! {
    rprintln!("{}", panic_info);
    loop {}
}

#[esp_hal::main]
fn main() -> ! {
    rtt_target::rtt_init_print!();
    esp_alloc::heap_allocator!(#[esp_hal::ram(reclaimed)] size: 66320);

    let mut app = init();

    loop {
        if let Err(error) = run_iteration(&mut app) {
            rprintln!("{error}");

            #[expect(unused_variables)]
            if let Err(render_error) = screen::render(&mut app.screen, screen::error::view(&error))
            {
                rprintln!("{render_error}");
            }
        }
    }
}
