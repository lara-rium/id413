pub mod add_medication;
pub mod error;
pub mod medication;
pub mod menu;

use crate::error::Error;
use embedded_graphics::Drawable;
use embedded_graphics::pixelcolor::BinaryColor;
use esp_hal::Blocking;
use esp_hal::i2c::master::I2c;
use esp_hal::time::Instant;
use ssd1306::{
    I2CDisplayInterface,
    mode::{BufferedGraphicsMode, DisplayConfig as _},
    prelude::{DisplayRotation, DisplaySize as _, DisplaySize128x64, I2CInterface},
};
use u8g2_fonts::types::VerticalPosition;
use u8g2_fonts::{FontRenderer, U8g2TextStyle};

pub const HEIGHT: i32 = DisplaySize128x64::HEIGHT as i32;
pub const WIDTH: i32 = DisplaySize128x64::WIDTH as i32;

const FONT_24: &TextStyle = &U8g2TextStyle::from_renderer(
    FontRenderer::new_from_raw_data(include_bytes!("../assets/font_24.u8g2font")),
    BinaryColor::On,
);

const FONT_16_RENDERER: FontRenderer =
    FontRenderer::new_from_raw_data(include_bytes!("../assets/font_16.u8g2font"));
const FONT_16_HEIGHT: i32 = FONT_16_RENDERER.get_ascent() as i32;
const FONT_16_WIDTH: i32 = FONT_16_RENDERER
    .get_font_bounding_box(VerticalPosition::Top)
    .size
    .width
    .cast_signed();
const FONT_16: &TextStyle = &U8g2TextStyle::from_renderer(FONT_16_RENDERER, BinaryColor::On);

type TextStyle = U8g2TextStyle<BinaryColor>;

type Ssd1306 = ssd1306::Ssd1306<
    I2CInterface<I2c<'static, Blocking>>,
    DisplaySize128x64,
    BufferedGraphicsMode<DisplaySize128x64>,
>;

pub enum Kind {
    AddMedication(u8),
    AddMedicationFull,
    Medication,
    Menu(menu::Item),
    RemoveMedication,
}

pub struct Screen {
    is_awake: bool,
    last_rendered: Instant,
    last_wake: Instant,
    needs_redraw: bool,
    ssd1306: Ssd1306,
}

impl Screen {
    pub fn clear(&mut self) {
        self.ssd1306.clear_buffer();
    }

    fn draw<T>(&mut self, drawable: &T) -> Result<T::Output, Error>
    where
        T: Drawable<Color = BinaryColor>,
    {
        Ok(drawable.draw(&mut self.ssd1306)?)
    }

    #[must_use]
    pub const fn is_awake(&self) -> bool {
        self.is_awake
    }

    #[must_use]
    pub const fn last_rendered(&self) -> Instant {
        self.last_rendered
    }

    #[must_use]
    pub const fn needs_redraw(&self) -> bool {
        self.needs_redraw
    }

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
            last_wake: Instant::now(),
            is_awake: true,
            last_rendered: Instant::now(),
            needs_redraw: true,
        }
    }

    pub fn render(&mut self) -> Result<(), Error> {
        self.ssd1306.flush()?;

        self.last_rendered = Instant::now();
        self.needs_redraw = false;
        Ok(())
    }

    pub const fn request_redraw(&mut self) {
        self.needs_redraw = true;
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
