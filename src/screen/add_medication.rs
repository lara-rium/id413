use crate::error::Error;
use crate::screen::{self, FONT_16, Screen};
use alloc::string::ToString as _;
use buoyant::view::prelude::{Edges, HStack, HorizontalTextAlignment, Text, ViewModifier as _};

pub const ALPHABET: [char; 29] = [
    'A', 'B', 'C', 'Ç', 'D', 'E', 'F', 'G', 'Ğ', 'H', 'I', 'İ', 'J', 'K', 'L', 'M', 'N', 'O', 'Ö',
    'P', 'R', 'S', 'Ş', 'T', 'U', 'Ü', 'V', 'Y', 'Z',
];

pub fn draw(letter_index: usize, screen: &mut Screen) -> Result<(), Error> {
    #[expect(clippy::indexing_slicing)]
    let letter = ALPHABET[letter_index].to_string();

    let view = HStack::new((
        Text::new("İlaç harfi: ", &FONT_16),
        screen::underlined(Text::new(&letter, &FONT_16)),
    ));

    screen.draw(view)
}

pub fn draw_full_error(screen: &mut Screen) -> Result<(), Error> {
    let view = Text::new("Lütfen önce bir ilacı silin.", &FONT_16)
        .multiline_text_alignment(HorizontalTextAlignment::Center)
        .padding(Edges::Horizontal, 8);

    screen.draw(view)
}
