use core::convert::Infallible;
use core::fmt;
use core::fmt::{Display, Formatter};
use core::num::TryFromIntError;
use embedded_hal_bus::spi::DeviceError;
use esp_hal::spi;
use mipidsi::interface::SpiError;

type DisplayError = SpiError<DeviceError<spi::Error, Infallible>, Infallible>;

#[derive(Debug)]
pub enum Error {
    ActiveMedicationIndexUnderflow,
    CurrentTimestampOverflow,
    Display(spi::Error),
    ElapsedTimeOverflow,
    IndexOverflow,
    LabelIndexOutOfBounds,
    MedicationIndexOutOfBounds,
    NumberWidthOverflow,
    TryFromInt,
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        if f.alternate() {
            let code = match self {
                Self::ActiveMedicationIndexUnderflow => 0,
                Self::CurrentTimestampOverflow => 1,
                Self::Display(error) => match error {
                    spi::Error::DmaError(_) => 2,
                    spi::Error::FifoSizeExeeded => 3,
                    spi::Error::MaxDmaTransferSizeExceeded => 4,
                    spi::Error::Unknown => 5,
                    spi::Error::Unsupported => 6,
                    _ => 7,
                },
                Self::ElapsedTimeOverflow => 8,
                Self::IndexOverflow => 9,
                Self::LabelIndexOutOfBounds => 10,
                Self::MedicationIndexOutOfBounds => 11,
                Self::NumberWidthOverflow => 12,
                Self::TryFromInt => 13,
            };

            write!(f, "E{code}")
        } else {
            write!(f, "{self:?}")
        }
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

impl From<TryFromIntError> for Error {
    fn from(_: TryFromIntError) -> Self {
        Self::TryFromInt
    }
}
