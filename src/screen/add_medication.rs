use crate::screen::{self, FONT_16};
use alloc::string::ToString as _;
use buoyant::view::prelude::{
    Edges, HStack, HorizontalTextAlignment, Text, View, ViewModifier as _,
};
use embedded_graphics::pixelcolor::BinaryColor;

pub const ALPHABET: [char; 29] = [
    'A', 'B', 'C', 'Ç', 'D', 'E', 'F', 'G', 'Ğ', 'H', 'I', 'İ', 'J', 'K', 'L', 'M', 'N', 'O', 'Ö',
    'P', 'R', 'S', 'Ş', 'T', 'U', 'Ü', 'V', 'Y', 'Z',
];

#[must_use]
pub fn medications_full_view() -> impl View<BinaryColor, ()> {
    Text::new("Lütfen önce bir ilacı silin.", &FONT_16)
        .multiline_text_alignment(HorizontalTextAlignment::Center)
        .padding(Edges::Horizontal, 8)
}

#[must_use]
pub fn view(letter_index: usize) -> impl View<BinaryColor, ()> {
    #[expect(clippy::indexing_slicing)]
    let letter = ALPHABET[letter_index].to_string();

    HStack::new((
        Text::new("İlaç harfi: ", &FONT_16),
        screen::underlined(Text::new(letter, &FONT_16)),
    ))
}
