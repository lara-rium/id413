use core::fmt;
use core::fmt::{Display, Formatter};
use core::num::TryFromIntError;
use display_interface::DisplayError;
use time::error::ComponentRange;

#[derive(Debug)]
pub enum Error {
    Display(DisplayError),
    IndexOverflow,
    MedicationIndexOutOfBounds,
    Time(ComponentRange),
    TryFromInt(TryFromIntError),
}

impl From<ComponentRange> for Error {
    fn from(value: ComponentRange) -> Self {
        Self::Time(value)
    }
}

impl From<TryFromIntError> for Error {
    fn from(value: TryFromIntError) -> Self {
        Self::TryFromInt(value)
    }
}

impl From<DisplayError> for Error {
    fn from(value: DisplayError) -> Self {
        Self::Display(value)
    }
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        if f.alternate() {
            let code = match self {
                Self::Display(error) => match error {
                    DisplayError::InvalidFormatError => 0,
                    DisplayError::BusWriteError => 1,
                    DisplayError::DCError => 2,
                    DisplayError::CSError => 3,
                    DisplayError::DataFormatNotImplemented => 4,
                    DisplayError::RSError => 5,
                    DisplayError::OutOfBoundsError => 6,
                    _ => 7,
                },
                Self::Time(_) => 8,
                Self::TryFromInt(_) => 9,
                Self::MedicationIndexOutOfBounds => 10,
                Self::IndexOverflow => 11,
            };

            write!(f, "E{code}")
        } else {
            write!(f, "{self:?}")
        }
    }
}
