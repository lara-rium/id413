use core::fmt;
use core::fmt::{Display, Formatter};
use core::num::TryFromIntError;
use display_interface::DisplayError;
use time::error::ComponentRange;

#[derive(Debug)]
pub enum Error {
    MedicationIndexOutOfBounds,
    Time(ComponentRange),
    TryFromInt(TryFromIntError),
    U8g2(u8g2_fonts::Error<DisplayError>),
}

impl From<ComponentRange> for Error {
    fn from(error: ComponentRange) -> Self {
        Self::Time(error)
    }
}

impl From<TryFromIntError> for Error {
    fn from(value: TryFromIntError) -> Self {
        Self::TryFromInt(value)
    }
}

impl From<u8g2_fonts::Error<DisplayError>> for Error {
    fn from(value: u8g2_fonts::Error<DisplayError>) -> Self {
        Self::U8g2(value)
    }
}

impl From<DisplayError> for Error {
    fn from(error: DisplayError) -> Self {
        Self::U8g2(u8g2_fonts::Error::DisplayError(error))
    }
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        if f.alternate() {
            let code = match self {
                Self::U8g2(error) => match error {
                    u8g2_fonts::Error::BackgroundColorNotSupported => 0,
                    u8g2_fonts::Error::GlyphNotFound(_) => 1,
                    u8g2_fonts::Error::DisplayError(err) => match err {
                        DisplayError::InvalidFormatError => 2,
                        DisplayError::BusWriteError => 3,
                        DisplayError::DCError => 4,
                        DisplayError::CSError => 5,
                        DisplayError::DataFormatNotImplemented => 6,
                        DisplayError::RSError => 7,
                        DisplayError::OutOfBoundsError => 8,
                        _ => 9,
                    },
                },
                Self::Time(_) => 10,
                Self::TryFromInt(_) => 11,
                Self::MedicationIndexOutOfBounds => 12,
            };

            write!(f, "E{code}")
        } else {
            write!(f, "{self:?}")
        }
    }
}
