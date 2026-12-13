use crate::screen::{self, COLOR_DIM, FONT_32};
use buoyant::if_view;
use buoyant::view::prelude::{ForEach, Text, View, ViewModifier as _};
use embedded_graphics::pixelcolor::Rgb565;

const ITEMS: [Item; 2] = [Item::AddMedication, Item::RemoveMedication];

#[derive(Clone, Copy, Eq, PartialEq)]
pub enum Item {
    AddMedication,
    RemoveMedication,
}

const fn label(item: Item) -> &'static str {
    match item {
        Item::AddMedication => "İlaç ekle",
        Item::RemoveMedication => "İlaç sil",
    }
}

#[must_use]
pub const fn toggle(item: Item) -> Item {
    match item {
        Item::AddMedication => Item::RemoveMedication,
        Item::RemoveMedication => Item::AddMedication,
    }
}

#[must_use]
pub fn view(selected: Item) -> impl View<Rgb565, ()> {
    ForEach::<{ ITEMS.len() }>::new_vertical(&ITEMS, move |item| {
        let text = Text::new(label(*item), &FONT_32);

        if_view!((*item == selected) {
            screen::underlined(text)
        } else {
            text.foreground_color(COLOR_DIM)
        })
    })
    .with_spacing(40)
}
