mod input;
pub use input::Kid;

#[cfg(feature = "evdev")]
pub mod evdev;
#[cfg(feature = "olimexserial")]
pub mod olimexserial;
#[cfg(feature = "pn532serial")]
pub mod pn532serial;

pub mod input_kind;
