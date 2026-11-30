pub mod add_medication;
pub mod error;
pub mod medication;
pub mod menu;

use crate::error::Error;
use buoyant::layout::Alignment;
use buoyant::view::prelude::{AsDrawable as _, HStack, Rectangle, Text, View, ViewModifier as _};
use embedded_graphics::Drawable as _;
use embedded_graphics::geometry::OriginDimensions as _;
use embedded_graphics::pixelcolor::BinaryColor;
use esp_hal::Blocking;
use esp_hal::i2c::master::I2c;
use esp_hal::time::{Duration, Instant};
use ssd1306::{
    I2CDisplayInterface,
    mode::{BufferedGraphicsMode, DisplayConfig as _},
    prelude::{DisplayRotation, DisplaySize128x64, I2CInterface},
};
use u8g2_fonts::FontRenderer;

const FONT_16: FontRenderer =
    FontRenderer::new_from_raw_data(include_bytes!("../assets/font_16.u8g2font"));
const FONT_24: FontRenderer =
    FontRenderer::new_from_raw_data(include_bytes!("../assets/font_24.u8g2font"));

type Ssd1306 = ssd1306::Ssd1306<
    I2CInterface<I2c<'static, Blocking>>,
    DisplaySize128x64,
    BufferedGraphicsMode<DisplaySize128x64>,
>;

#[derive(Clone, Copy)]
pub enum Kind {
    AddMedicationDuplicate(u8),
    AddMedicationFull,
    LabelPicker(LabelPickerMode, u8),
    Medication,
    Menu(menu::Item),
    NoMedications,
}

#[derive(Clone, Copy)]
pub enum LabelPickerMode {
    Add,
    Remove,
}

pub struct Screen {
    is_awake: bool,
    last_interaction: Instant,
    last_rendered: Instant,
    needs_redraw: bool,
    ssd1306: Ssd1306,
}

#[must_use]
pub fn init(i2c: I2c<'static, Blocking>) -> Screen {
    let mut ssd1306 = ssd1306::Ssd1306::new(
        I2CDisplayInterface::new(i2c),
        DisplaySize128x64,
        DisplayRotation::Rotate0,
    )
    .into_buffered_graphics_mode();
    ssd1306.init().unwrap();

    let now = Instant::now();

    Screen {
        is_awake: true,
        last_interaction: now,
        last_rendered: now,
        needs_redraw: true,
        ssd1306,
    }
}

#[must_use]
pub const fn is_awake(screen: &Screen) -> bool {
    screen.is_awake
}

#[must_use]
pub fn label_picker_view(label: &str) -> impl View<BinaryColor, ()> {
    HStack::new((
        Text::new("İlaç harfi: ", &FONT_16),
        underlined(Text::new(label, &FONT_16)),
    ))
}

pub fn record_interaction(screen: &mut Screen) {
    screen.last_interaction = Instant::now();
}

pub fn render<T>(screen: &mut Screen, view: T) -> Result<(), Error>
where
    T: View<BinaryColor, ()>,
{
    screen.ssd1306.clear_buffer();

    view.flex_frame()
        .with_infinite_max_dimensions()
        .as_drawable(screen.ssd1306.size(), BinaryColor::On, &mut ())
        .draw(&mut screen.ssd1306)?;

    screen.ssd1306.flush()?;
    screen.last_rendered = Instant::now();
    screen.needs_redraw = false;

    Ok(())
}

pub const fn request_redraw(screen: &mut Screen) {
    screen.needs_redraw = true;
}

#[must_use]
pub fn should_render(screen: &Screen) -> bool {
    screen.needs_redraw || screen.last_rendered.elapsed() >= Duration::from_secs(1)
}

pub fn tick(screen: &mut Screen) -> Result<(), Error> {
    if screen.last_interaction.elapsed().as_secs() >= 30 && screen.is_awake {
        screen.ssd1306.set_display_on(false)?;
        screen.is_awake = false;
    }

    Ok(())
}

fn underlined<T>(view: T) -> impl View<BinaryColor, ()>
where
    T: View<BinaryColor, ()>,
{
    view.overlay(Alignment::Bottom, Rectangle.frame().with_height(2))
}

pub fn wake(screen: &mut Screen) -> Result<(), Error> {
    screen.ssd1306.set_display_on(true)?;
    screen.is_awake = true;
    screen.last_interaction = Instant::now();

    Ok(())
}
