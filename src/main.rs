// TODO: avoid unwraps
// TODO: rewrite in functional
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
use crate::screen::{Screen, add_medication, menu};
use alloc::borrow::ToOwned as _;
use alloc::string::ToString as _;
use alloc::vec;
use alloc::vec::Vec;
use core::panic::PanicInfo;
use esp_hal::clock::CpuClock;
use esp_hal::i2c;
use esp_hal::i2c::master::I2c;
use esp_hal::time::Duration;
use rtt_target::rprintln;
use screen::medication::draw_labels;

esp_bootloader_esp_idf::esp_app_desc!();

const MAX_MEDICATIONS: usize = 8;

pub struct App {
    active_medication: usize,
    inputs: Inputs,
    medications: Vec<Medication>,
    screen: Screen,
    screen_kind: screen::Kind,
}

impl App {
    fn handle_input(&mut self) -> Result<(), Error> {
        let input = self.inputs.pressed();

        if input == input::Kind::None {
            return Ok(());
        }

        if !self.screen.is_awake() {
            return self.screen.wake();
        }

        self.screen.request_redraw();

        // TODO: split this up
        match self.screen_kind {
            screen::Kind::Medication => {
                let medication_count = self.medications.len();

                match input {
                    input::Kind::Right => {
                        self.active_medication = (self.active_medication + 1) % medication_count;
                    }
                    input::Kind::Left => {
                        self.active_medication =
                            (self.active_medication + medication_count - 1) % medication_count;
                    }
                    input::Kind::Key => self
                        .medications
                        .get_mut(self.active_medication)
                        .ok_or(Error::MedicationIndexOutOfBounds)?
                        .update()?,
                    input::Kind::KeyHold => {
                        self.screen_kind = screen::Kind::Menu(menu::Item::AddMedication);
                    }
                    input::Kind::None => {}
                }
            }
            screen::Kind::Menu(selected) => match input {
                input::Kind::Left | input::Kind::Right => {
                    self.screen_kind = screen::Kind::Menu(selected.toggle());
                }
                input::Kind::Key => {
                    self.screen_kind = match selected {
                        // Block entering the letter picker once 8 medications
                        // exist so a 9th can't be pushed.
                        menu::Item::AddMedication => {
                            if self.medications.len() < MAX_MEDICATIONS {
                                screen::Kind::AddMedication(0)
                            } else {
                                screen::Kind::AddMedicationFull
                            }
                        }
                        menu::Item::RemoveMedication => screen::Kind::RemoveMedication,
                    };
                }
                input::Kind::KeyHold => {
                    self.screen_kind = screen::Kind::Medication;
                }
                input::Kind::None => {}
            },
            screen::Kind::AddMedication(letter_index) => {
                let alphabet_length = add_medication::ALPHABET.len();

                match input {
                    input::Kind::Left => {
                        self.screen_kind = screen::Kind::AddMedication(
                            (letter_index + alphabet_length - 1) % alphabet_length,
                        );
                    }
                    input::Kind::Right => {
                        self.screen_kind =
                            screen::Kind::AddMedication((letter_index + 1) % alphabet_length);
                    }
                    input::Kind::Key => {
                        // TODO: no-op if label already exists
                        #[expect(clippy::indexing_slicing)]
                        let letter = add_medication::ALPHABET[letter_index];

                        self.medications.push(Medication::new(letter.to_string()));
                        self.active_medication = self.medications.len() - 1;
                        self.screen_kind = screen::Kind::Medication;
                    }
                    input::Kind::KeyHold => {
                        self.screen_kind = screen::Kind::Medication;
                    }
                    input::Kind::None => {}
                }
            }
            screen::Kind::AddMedicationFull => {
                if matches!(input, input::Kind::Key | input::Kind::KeyHold) {
                    self.screen_kind = screen::Kind::Medication;
                }
            }
            screen::Kind::RemoveMedication => {}
        }

        Ok(())
    }

    fn new() -> Self {
        let peripherals = esp_hal::init(esp_hal::Config::default().with_cpu_clock(CpuClock::max()));

        Self {
            active_medication: 0,
            screen: Screen::new(
                I2c::new(peripherals.I2C0, i2c::master::Config::default())
                    .unwrap()
                    .with_scl(peripherals.GPIO6)
                    .with_sda(peripherals.GPIO7),
            ),
            inputs: Inputs::new(peripherals.GPIO4, peripherals.GPIO1, peripherals.GPIO3),
            medications: vec![
                Medication::new("A".to_owned()),
                Medication::new("B".to_owned()),
                Medication::new("C".to_owned()),
                Medication::new("D".to_owned()),
                Medication::new("E".to_owned()),
                Medication::new("F".to_owned()),
                Medication::new("G".to_owned()),
            ],
            screen_kind: screen::Kind::Medication,
        }
    }

    fn render(&mut self) -> Result<(), Error> {
        if !self.screen.needs_redraw()
            && self.screen.last_rendered().elapsed() < Duration::from_secs(1)
        {
            return Ok(());
        }

        self.screen.clear();

        match self.screen_kind {
            screen::Kind::Medication => {
                let medication = self
                    .medications
                    .get(self.active_medication)
                    .ok_or(Error::MedicationIndexOutOfBounds)?;

                draw_labels(&self.medications, self.active_medication, &mut self.screen)?;
                medication.draw(&mut self.screen)?;
            }
            screen::Kind::Menu(selected) => menu::draw(selected, &mut self.screen)?,
            screen::Kind::AddMedication(letter_index) => {
                add_medication::draw(letter_index, &mut self.screen)?;
            }
            screen::Kind::AddMedicationFull => add_medication::draw_full_error(&mut self.screen)?,
            screen::Kind::RemoveMedication => {}
        }

        self.screen.render()
    }

    fn run_iteration(&mut self) -> Result<(), Error> {
        self.handle_input()?;

        self.screen.tick()?;
        self.render()?;

        Ok(())
    }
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

    let mut app = App::new();

    loop {
        if let Err(error) = app.run_iteration() {
            rprintln!("{error}");

            app.screen.clear();

            #[expect(unused_variables)]
            if let Err(render_error) =
                screen::error::draw(&error, &mut app.screen).and_then(|()| app.screen.render())
            {
                rprintln!("{render_error}");
            }
        }
    }
}
