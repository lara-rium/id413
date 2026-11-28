pub mod error;
pub mod medication;

use crate::error::Error;
use crate::screen::medication::Medication;
use esp_hal::Blocking;
use esp_hal::i2c::master::I2c;
use esp_hal::time::Instant;
use ssd1306::{
    I2CDisplayInterface,
    mode::{BufferedGraphicsMode, DisplayConfig as _},
    prelude::{DisplayRotation, DisplaySize128x64, I2CInterface},
};
use u8g2_fonts::FontRenderer;

const FONT_32: &[u8] = include_bytes!("../assets/font_32.u8g2font");
const FONT_16: &[u8] = include_bytes!("../assets/font_16.u8g2font");

type Ssd1306 = ssd1306::Ssd1306<
    I2CInterface<I2c<'static, Blocking>>,
    DisplaySize128x64,
    BufferedGraphicsMode<DisplaySize128x64>,
>;

pub enum Kind {
    Medication(Medication),
}

impl Kind {
    pub fn render(&self, screen: &mut Screen) -> Result<(), Error> {
        match self {
            Self::Medication(medication) => medication.render(screen),
        }
    }
}

pub struct Screen {
    font_16_renderer: FontRenderer,
    font_32_renderer: FontRenderer,
    is_awake: bool,
    last_wake: Instant,
    last_rendered: Instant,
    ssd1306: Ssd1306,
}

impl Screen {
    fn after_render(&mut self) -> Result<(), Error> {
        self.ssd1306.flush()?;
        self.last_rendered = Instant::now();

        Ok(())
    }

    fn before_render(&mut self) {
        self.ssd1306.clear_buffer();
    }

    #[must_use]
    pub const fn is_awake(&self) -> bool {
        self.is_awake
    }

    #[expect(clippy::large_stack_frames)]
    #[must_use]
    pub fn new(i2c: I2c<'static, Blocking>) -> Self {
        let mut ssd1306 = ssd1306::Ssd1306::new(
            I2CDisplayInterface::new(i2c),
            DisplaySize128x64,
            DisplayRotation::Rotate0,
        )
        .into_buffered_graphics_mode();
        ssd1306.init().unwrap();

        Self {
            ssd1306,
            font_32_renderer: FontRenderer::new_from_raw_data(FONT_32),
            font_16_renderer: FontRenderer::new_from_raw_data(FONT_16),
            last_wake: Instant::now(),
            is_awake: true,
            last_rendered: Instant::now(),
        }
    }

    fn set_awake(&mut self, is_awake: bool) -> Result<(), Error> {
        self.ssd1306.set_display_on(is_awake)?;
        self.is_awake = is_awake;

        Ok(())
    }

    pub fn tick(&mut self) -> Result<(), Error> {
        if self.last_wake.elapsed().as_secs() >= 30 && self.is_awake {
            self.set_awake(false)?;
        }

        Ok(())
    }

    pub fn wake(&mut self) -> Result<(), Error> {
        self.last_wake = Instant::now();

        self.set_awake(true)?;
        Ok(())
    }
}
