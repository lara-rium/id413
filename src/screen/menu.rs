use crate::error::Error;
use crate::screen::{self, FONT_16, Screen};
use buoyant::if_view;
use buoyant::view::prelude::{ForEach, Text};

#[derive(Clone, Copy, Eq, PartialEq)]
pub enum Item {
    AddMedication,
    RemoveMedication,
}

impl Item {
    const ALL: [Self; 2] = [Self::AddMedication, Self::RemoveMedication];

    const fn label(self) -> &'static str {
        match self {
            Self::AddMedication => "İlaç ekle",
            Self::RemoveMedication => "İlaç sil",
        }
    }

    #[must_use]
    pub const fn toggle(self) -> Self {
        match self {
            Self::AddMedication => Self::RemoveMedication,
            Self::RemoveMedication => Self::AddMedication,
        }
    }
}

pub fn draw(selected: Item, screen: &mut Screen) -> Result<(), Error> {
    let view = ForEach::<{ Item::ALL.len() }>::new_vertical(&Item::ALL, |item| {
        let text = Text::new(item.label(), &FONT_16);

        if_view!((*item == selected) {
            screen::underlined(text)
        } else {
            text
        })
    })
    .with_spacing(16);

    screen.draw(view)
}
