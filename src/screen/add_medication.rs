use crate::screen;
use buoyant::view::prelude::View;
use embedded_graphics::pixelcolor::Rgb565;

pub const ALPHABET: [&str; 29] = [
    "A", "B", "C", "Ç", "D", "E", "F", "G", "Ğ", "H", "I", "İ", "J", "K", "L", "M", "N", "O", "Ö",
    "P", "R", "S", "Ş", "T", "U", "Ü", "V", "Y", "Z",
];

#[must_use]
pub fn duplicate_label_view() -> impl View<Rgb565, ()> {
    screen::message_view("Lütfen kullanılmayan bir harf seçin.")
}

#[must_use]
pub fn medications_full_view() -> impl View<Rgb565, ()> {
    screen::message_view("Lütfen önce bir ilacı silin.")
}
