#![no_std]
#![no_main]

mod buttons;
mod clock;
mod display;
mod error;

extern crate alloc;

use crate::buttons::Buttons;
use crate::clock::Clock;
use crate::display::Display;
use crate::error::Error;
use alloc::format;
use core::panic::PanicInfo;
use esp_hal::clock::CpuClock;
use esp_hal::i2c;
use esp_hal::i2c::master::I2c;
use rtt_target::rprintln;

esp_bootloader_esp_idf::esp_app_desc!();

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

    let peripherals = esp_hal::init(esp_hal::Config::default().with_cpu_clock(CpuClock::max()));

    let mut display = Display::new(
        I2c::new(peripherals.I2C0, i2c::master::Config::default())
            .unwrap()
            .with_scl(peripherals.GPIO4)
            .with_sda(peripherals.GPIO3),
    );
    let buttons = Buttons::new(peripherals.GPIO21, peripherals.GPIO10, peripherals.GPIO20);
    let mut clock = Clock::new();

    loop {
        if let Err(error) = iteration(&mut display, &buttons, &mut clock) {
            rprintln!("{error}");
            let _: Result<_, _> = display.print(&format!("{error:#}"), "");
        }
    }
}

fn iteration(display: &mut Display, buttons: &Buttons, clock: &mut Clock) -> Result<(), Error> {
    if buttons.update_clock.is_low() {
        clock.update()?;
        display.wake()?;
    }

    if buttons.undo_clock.is_low() {
        clock.undo();
        display.wake()?;
    }

    if buttons.wake_screen.is_low() {
        display.wake()?;
    }

    display.tick()?;

    let clock_text = clock.text()?;
    display.print(&clock_text.date, &clock_text.time)?;

    Ok(())
}
