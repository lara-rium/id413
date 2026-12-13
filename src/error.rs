use core::convert::Infallible;
use core::fmt;
use core::fmt::{Display, Formatter};
use core::num::TryFromIntError;
use embedded_hal_bus::spi::DeviceError;
use esp_hal::spi;
use mipidsi::interface::SpiError;
use time::error::ComponentRange;

pub type DisplayError = SpiError<DeviceError<spi::Error, Infallible>, Infallible>;

#[derive(Debug)]
pub enum Error {
    ActiveMedicationIndexUnderflow,
    CurrentTimestampOverflow,
    Display(spi::Error),
    ElapsedTimeOverflow,
    IndexOverflow,
    InitialMedicationDatetimeUnderflow,
    LabelIndexOutOfBounds,
    MedicationIndexOutOfBounds,
    NumberWidthOverflow,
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
        match value {
            SpiError::Spi(DeviceError::Spi(error)) => Self::Display(error),
            SpiError::Spi(DeviceError::Cs(infallible)) | SpiError::Dc(infallible) => {
                match infallible {}
            }
        }
    }
}

impl From<Infallible> for Error {
    fn from(value: Infallible) -> Self {
        match value {}
    }
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        if f.alternate() {
            let code = match self {
                Self::Display(error) => match error {
                    spi::Error::DmaError(_) => 0,
                    spi::Error::FifoSizeExeeded => 1,
                    spi::Error::MaxDmaTransferSizeExceeded => 2,
                    spi::Error::Unsupported => 3,
                    spi::Error::Unknown => 4,
                    _ => 5,
                },
                Self::Time(_) => 6,
                Self::TryFromInt(_) => 7,
                Self::MedicationIndexOutOfBounds => 8,
                Self::IndexOverflow => 9,
                Self::ActiveMedicationIndexUnderflow => 10,
                Self::CurrentTimestampOverflow => 11,
                Self::ElapsedTimeOverflow => 12,
                Self::InitialMedicationDatetimeUnderflow => 13,
                Self::LabelIndexOutOfBounds => 14,
                Self::NumberWidthOverflow => 15,
            };

            write!(f, "E{code}")
        } else {
            write!(f, "{self:?}")
        }
    }
}
