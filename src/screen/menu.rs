use crate::screen::{self, FONT_16};
use buoyant::if_view;
use buoyant::view::prelude::{ForEach, Text, View};
use embedded_graphics::pixelcolor::BinaryColor;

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
pub fn view(selected: Item) -> impl View<BinaryColor, ()> {
    ForEach::<{ ITEMS.len() }>::new_vertical(&ITEMS, move |item| {
        let text = Text::new(label(*item), &FONT_16);

        if_view!((*item == selected) {
            screen::underlined(text)
        } else {
            text
        })
    })
    .with_spacing(16)
}
