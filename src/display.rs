use alloc::borrow::ToOwned;
use alloc::string::String;
use embedded_graphics::{geometry::Point, pixelcolor::BinaryColor};
use esp_hal::Blocking;
use esp_hal::i2c::master::I2c;
use esp_hal::time::Instant;
use ssd1306::{
    I2CDisplayInterface,
    mode::{BufferedGraphicsMode, DisplayConfig as _},
    prelude::{DisplayRotation, DisplaySize128x64, I2CInterface},
};
use u8g2_fonts::{
    FontRenderer,
    types::{FontColor, HorizontalAlignment, VerticalPosition},
};

use crate::error::Error;

const FONT_32: &[u8] = include_bytes!("../assets/font_32.u8g2font");
const FONT_16: &[u8] = include_bytes!("../assets/font_16.u8g2font");

type Ssd1306 = ssd1306::Ssd1306<
    I2CInterface<I2c<'static, Blocking>>,
    DisplaySize128x64,
    BufferedGraphicsMode<DisplaySize128x64>,
>;

#[derive(PartialEq)]
pub struct Text {
    pub large: String,
    pub small: String,
}

impl From<String> for Text {
    fn from(value: String) -> Self {
        Self {
            large: "".to_owned(),
            small: value,
        }
    }
}

pub struct Display {
    font_16_renderer: FontRenderer,
    font_32_renderer: FontRenderer,
    last_wake: Instant,
    ssd1306: Ssd1306,
    text: Text,
}

impl Display {
    #[expect(clippy::large_stack_frames)]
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
            text: Text {
                large: "".to_owned(),
                small: "".to_owned(),
            },
        }
    }

    pub fn print(&mut self, text: Text) -> Result<(), Error> {
        if self.text == text {
            return Ok(());
        }

        self.ssd1306.clear_buffer();

        match (text.small.as_ref(), text.large.as_ref()) {
            ("", large) => {
                self.font_32_renderer.render_aligned(
                    large,
                    Point::new(63, 31),
                    VerticalPosition::Center,
                    HorizontalAlignment::Center,
                    FontColor::Transparent(BinaryColor::On),
                    &mut self.ssd1306,
                )?;
            }
            (small, "") => {
                self.font_16_renderer.render_aligned(
                    small,
                    Point::new(63, 31),
                    VerticalPosition::Center,
                    HorizontalAlignment::Center,
                    FontColor::Transparent(BinaryColor::On),
                    &mut self.ssd1306,
                )?;
            }
            (small, large) => {
                self.font_16_renderer.render_aligned(
                    small,
                    Point::new(63, 0),
                    VerticalPosition::Top,
                    HorizontalAlignment::Center,
                    FontColor::Transparent(BinaryColor::On),
                    &mut self.ssd1306,
                )?;

                self.font_32_renderer.render_aligned(
                    large,
                    Point::new(63, 63),
                    VerticalPosition::Bottom,
                    HorizontalAlignment::Center,
                    FontColor::Transparent(BinaryColor::On),
                    &mut self.ssd1306,
                )?;
            }
        }

        self.ssd1306.flush()?;

        self.text = text;

        Ok(())
    }

    pub fn tick(&mut self) -> Result<(), Error> {
        if self.last_wake.elapsed().as_secs() >= 30 {
            self.ssd1306.set_display_on(false)?;
        }

        Ok(())
    }

    pub fn wake(&mut self) -> Result<(), Error> {
        self.last_wake = Instant::now();

        self.ssd1306.set_display_on(true)?;

        Ok(())
    }
}
