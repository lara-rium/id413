use crate::screen::FONT_16;
use buoyant::view::prelude::{HorizontalTextAlignment, Text, View};
use embedded_graphics::pixelcolor::BinaryColor;

pub const ALPHABET: [&str; 29] = [
    "A", "B", "C", "Ç", "D", "E", "F", "G", "Ğ", "H", "I", "İ", "J", "K", "L", "M", "N", "O", "Ö",
    "P", "R", "S", "Ş", "T", "U", "Ü", "V", "Y", "Z",
];

#[must_use]
pub fn duplicate_label_view() -> impl View<BinaryColor, ()> {
    message_view("Kullanılmayan bir harf seçin.")
}

#[must_use]
pub fn medications_full_view() -> impl View<BinaryColor, ()> {
    message_view("Lütfen önce bir ilacı silin.")
}

fn message_view(message: &'static str) -> impl View<BinaryColor, ()> {
    Text::new(message, &FONT_16).multiline_text_alignment(HorizontalTextAlignment::Center)
}
