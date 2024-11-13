mod input;
pub use input::Kid;

#[cfg(feature = "evdev")]
pub mod evdev;
#[cfg(feature = "pn532")]
pub mod pn532serial;
#[cfg(feature = "serialport")]
pub mod olimexserial;

pub mod input_kind;
