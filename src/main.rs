#![no_std]
#![no_main]

mod error;
mod input;
pub mod screen;

extern crate alloc;

use crate::error::Error;
use crate::input::{Inputs, Kind};
use crate::screen::Screen;
use crate::screen::medication::Medication;
use core::panic::PanicInfo;
use esp_hal::clock::CpuClock;
use esp_hal::i2c;
use esp_hal::i2c::master::I2c;
use rtt_target::rprintln;

esp_bootloader_esp_idf::esp_app_desc!();

pub struct App {
    inputs: Inputs,
    screen: Screen,
    screen_kind: screen::Kind,
}

impl App {
    #[expect(clippy::large_stack_frames)]
    fn new() -> Self {
        let peripherals = esp_hal::init(esp_hal::Config::default().with_cpu_clock(CpuClock::max()));

        Self {
            screen: Screen::new(
                I2c::new(peripherals.I2C0, i2c::master::Config::default())
                    .unwrap()
                    .with_scl(peripherals.GPIO6)
                    .with_sda(peripherals.GPIO7),
            ),
            inputs: Inputs::new(peripherals.GPIO4, peripherals.GPIO1, peripherals.GPIO3),
            screen_kind: screen::Kind::Medication(Medication::new('a')),
        }
    }

    fn run_iteration(&mut self) -> Result<(), Error> {
        let pressed = self.inputs.pressed();

        if pressed != Kind::None && !self.screen.is_awake() {
            self.screen.wake()?;
        }

        self.screen.tick()?;
        self.screen_kind.render(&mut self.screen)?;

        Ok(())
    }
}

#[panic_handler]
fn panic(panic_info: &PanicInfo<'_>) -> ! {
    rprintln!("{}", panic_info);
    loop {}
}

#[expect(clippy::large_stack_frames)]
#[esp_hal::main]
fn main() -> ! {
    rtt_target::rtt_init_print!();
    esp_alloc::heap_allocator!(#[esp_hal::ram(reclaimed)] size: 66320);

    let mut app = App::new();

    loop {
        if let Err(error) = app.run_iteration() {
            rprintln!("{error}");

            #[expect(unused_variables)]
            if let Err(render_error) = screen::error::render(&mut app.screen, &error) {
                rprintln!("{render_error}");
            }
        }
    }
}
