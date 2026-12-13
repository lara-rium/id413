pub mod add_medication;
pub mod error;
pub mod label_picker;
pub mod medication;
pub mod menu;
pub mod no_medication;

use crate::error::Error;
use alloc::boxed::Box;
use alloc::vec;
use buoyant::layout::Alignment;
use buoyant::view::prelude::{
    AsDrawable as _, Edges, HorizontalTextAlignment, Rectangle, Text, View, ViewModifier as _,
};
use embedded_graphics::Drawable as _;
use embedded_graphics::draw_target::DrawTarget as _;
use embedded_graphics::framebuffer::{Framebuffer, buffer_size};
use embedded_graphics::geometry::OriginDimensions as _;
use embedded_graphics::image::ImageDrawable as _;
use embedded_graphics::pixelcolor::Rgb565;
use embedded_graphics::pixelcolor::raw::{LittleEndian, RawU16};
use embedded_hal_bus::spi::{ExclusiveDevice, NoDelay};
use esp_hal::Blocking;
use esp_hal::delay::Delay;
use esp_hal::gpio::Output;
use esp_hal::spi::master::Spi;
use esp_hal::time::{Duration, Instant};
use mipidsi::interface::SpiInterface;
use mipidsi::models::ST7789;
use mipidsi::options::{ColorInversion, Orientation, Rotation};
use u8g2_fonts::FontRenderer;

const COLOR_BACKGROUND: Rgb565 = Rgb565::new(0x0D >> 3, 0x15 >> 2, 0x12 >> 3);
const COLOR_BRIGHT: Rgb565 = Rgb565::new(0xAD >> 3, 0xF0 >> 2, 0xD4 >> 3);
const COLOR_DIM: Rgb565 = Rgb565::new(0x1F >> 3, 0xD8 >> 2, 0xA4 >> 3);
const FONT_32: FontRenderer =
    FontRenderer::new_from_raw_data(include_bytes!("../assets/font_32.u8g2font"));
const FONT_64: FontRenderer =
    FontRenderer::new_from_raw_data(include_bytes!("../assets/font_64.u8g2font"));
const HEIGHT: usize = 240;
const WIDTH: usize = 240;

type Display =
    mipidsi::Display<SpiInterface<'static, SpiDevice, Output<'static>>, ST7789, Output<'static>>;
type DisplayFramebuffer = Framebuffer<
    Rgb565,
    RawU16,
    LittleEndian,
    WIDTH,
    HEIGHT,
    { buffer_size::<Rgb565>(WIDTH, HEIGHT) },
>;
type SpiDevice = ExclusiveDevice<Spi<'static, Blocking>, Output<'static>, NoDelay>;

#[derive(Clone, Copy)]
pub enum Kind {
    AddMedicationDuplicate(u8),
    AddMedicationFull,
    LabelPicker(label_picker::Mode, u8),
    Medication,
    Menu(menu::Item),
    NoMedications,
}

pub struct Screen {
    backlight: Output<'static>,
    display: Display,
    framebuffer: Box<DisplayFramebuffer>,
    is_awake: bool,
    last_interaction: Instant,
    last_rendered: Instant,
    needs_redraw: bool,
}

#[expect(clippy::large_stack_frames, clippy::unwrap_used)]
#[must_use]
pub fn init(
    spi: Spi<'static, Blocking>,
    chip_select: Output<'static>,
    data_command: Output<'static>,
    reset: Output<'static>,
    backlight: Output<'static>,
) -> Screen {
    let spi_device = ExclusiveDevice::new_no_delay(spi, chip_select).unwrap();
    let buffer = Box::leak(vec![0; 512].into_boxed_slice());
    let interface = SpiInterface::new(spi_device, data_command, buffer);

    let display = mipidsi::Builder::new(ST7789, interface)
        .display_size(240, 240)
        .invert_colors(ColorInversion::Inverted)
        .orientation(Orientation::new().rotate(Rotation::Deg180))
        .reset_pin(reset)
        .init(&mut Delay::new())
        .unwrap();

    let now = Instant::now();

    Screen {
        backlight,
        display,
        framebuffer: Box::new(DisplayFramebuffer::new()),
        is_awake: true,
        last_interaction: now,
        last_rendered: now,
        needs_redraw: true,
    }
}

#[must_use]
pub const fn is_awake(screen: &Screen) -> bool {
    screen.is_awake
}

fn message_view(message: &'static str) -> impl View<Rgb565, ()> {
    Text::new(message, &FONT_32)
        .multiline_text_alignment(HorizontalTextAlignment::Center)
        .padding(Edges::Horizontal, 16)
}

pub fn record_interaction(screen: &mut Screen) {
    screen.last_interaction = Instant::now();
}

pub fn render<T>(screen: &mut Screen, view: T) -> Result<(), Error>
where
    T: View<Rgb565, ()>,
{
    screen.framebuffer.clear(COLOR_BACKGROUND)?;

    view.flex_frame()
        .with_infinite_max_dimensions()
        .as_drawable(screen.framebuffer.size(), COLOR_BRIGHT, &mut ())
        .draw(&mut *screen.framebuffer)?;

    screen.framebuffer.as_image().draw(&mut screen.display)?;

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
        screen.backlight.set_low();
        screen.display.sleep(&mut Delay::new())?;
        screen.is_awake = false;
    }

    Ok(())
}

fn underlined<T>(view: T) -> impl View<Rgb565, ()>
where
    T: View<Rgb565, ()>,
{
    view.overlay(Alignment::Bottom, Rectangle.frame().with_height(4))
}

pub fn wake(screen: &mut Screen) -> Result<(), Error> {
    screen.display.wake(&mut Delay::new())?;
    screen.backlight.set_high();
    screen.is_awake = true;
    screen.last_interaction = Instant::now();

    Ok(())
}
