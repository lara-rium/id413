// TODO: reserve some battery for timekeeping etc (can't w/o components)
// TODO: add battery low indicator (can't w/o components)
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
use crate::screen::{Screen, add_medication, label_picker, medication, menu, no_medication};
use alloc::vec;
use alloc::vec::Vec;
use core::panic::PanicInfo;
use esp_hal::clock::CpuClock;
use esp_hal::gpio::{Event, Level, Output, OutputConfig};
use esp_hal::rtc_cntl::sleep::{LowPower, RtcSleepConfig};
use esp_hal::spi;
use esp_hal::spi::master::Spi;
use esp_hal::time::{Duration, Instant, Rate};
use rtt_target::rprintln;

esp_bootloader_esp_idf::esp_app_desc!();

pub const MAX_MEDICATIONS: usize = 8;

struct App {
    active_medication: usize,
    inputs: Inputs,
    last_interaction: Instant,
    low_power: LowPower<'static>,
    medications: Vec<Medication>,
    screen: Screen,
    screen_kind: screen::Kind,
}

fn cycle_index(index: usize, length: usize, input: input::Kind) -> Result<usize, Error> {
    let offset = if input == input::Kind::Left { -1 } else { 1 };

    index
        .checked_add(length)
        .and_then(|shifted| shifted.checked_add_signed(offset))
        .and_then(|adjusted| adjusted.checked_rem(length))
        .ok_or(Error::IndexOverflow)
}

fn handle_input(app: &mut App) -> Result<(), Error> {
    let input = input::read(&mut app.inputs);

    if input == input::Kind::None {
        return Ok(());
    }

    app.last_interaction = Instant::now();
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
        screen::Kind::NoMedications => {
            if input == input::Kind::KeyHold {
                app.screen_kind = screen::Kind::LabelPicker(label_picker::Mode::Add, 0);
            }
        }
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
                let label = add_medication::ALPHABET
                    .get(usize::from(index))
                    .copied()
                    .ok_or(Error::LabelIndexOutOfBounds)?;

                match medication::add(&mut app.medications, label)? {
                    medication::AddOutcome::Added => {
                        app.active_medication = app
                            .medications
                            .len()
                            .checked_sub(1)
                            .ok_or(Error::ActiveMedicationIndexUnderflow)?;
                        app.screen_kind = screen::Kind::Medication;
                    }
                    medication::AddOutcome::Duplicate => {
                        app.screen_kind = screen::Kind::AddMedicationDuplicate(index);
                    }
                }
            }
            label_picker::Mode::Remove => {
                match medication::remove(&mut app.medications, usize::from(index))? {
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
            app.screen_kind = if app.medications.is_empty() {
                screen::Kind::NoMedications
            } else {
                screen::Kind::Medication
            };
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

#[expect(clippy::unwrap_used)]
fn init() -> App {
    let peripherals = esp_hal::init(esp_hal::Config::default().with_cpu_clock(CpuClock::max()));

    App {
        active_medication: 0,
        inputs: input::init(peripherals.GPIO3, peripherals.GPIO0, peripherals.GPIO1),
        last_interaction: Instant::now(),
        low_power: LowPower::new(peripherals.LPWR),
        medications: vec![],
        screen: screen::init(
            Spi::new(
                peripherals.SPI2,
                spi::master::Config::default()
                    .with_frequency(Rate::from_mhz(26))
                    .with_mode(spi::Mode::_3),
            )
            .unwrap()
            .with_sck(peripherals.GPIO4)
            .with_mosi(peripherals.GPIO6),
            Output::new(peripherals.GPIO2, Level::High, OutputConfig::default()),
            Output::new(peripherals.GPIO5, Level::Low, OutputConfig::default()),
            Output::new(peripherals.GPIO7, Level::High, OutputConfig::default()),
            Output::new(peripherals.GPIO10, Level::High, OutputConfig::default()),
        ),
        screen_kind: screen::Kind::NoMedications,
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
                label_picker::Mode::Add => add_medication::ALPHABET
                    .get(usize::from(index))
                    .copied()
                    .ok_or(Error::LabelIndexOutOfBounds)?,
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
        screen::Kind::NoMedications => screen::render(&mut app.screen, no_medication::view()),
    }
}

fn run_iteration(app: &mut App) -> Result<(), Error> {
    handle_input(app)?;

    if app.last_interaction.elapsed() >= Duration::from_secs(30) {
        sleep(app)?;
        return Ok(());
    }

    render(app)
}

fn sleep(app: &mut App) -> Result<(), Error> {
    screen::sleep(&mut app.screen)?;

    let key = input::key_pin(&mut app.inputs);
    key.listen(Event::LowLevel);
    app.low_power.sleep_light(RtcSleepConfig::default());
    key.unlisten();

    screen::wake(&mut app.screen)?;
    render(app)?;

    while input::key_pin(&mut app.inputs).is_low() {}

    app.last_interaction = Instant::now();

    Ok(())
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
    esp_alloc::heap_allocator!(size: 128 * 1024);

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
