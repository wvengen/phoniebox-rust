mod input;
pub use input::Kid;

#[cfg(feature = "evdev")]
mod evdev;
#[cfg(feature = "evdev")]
pub use evdev::Evdev;

#[cfg(feature = "pn532")]
mod pn532serial;
#[cfg(feature = "pn532")]
pub use pn532serial::Pn532Serial;

#[cfg(feature = "serialport")]
mod olimexserial;
#[cfg(feature = "serialport")]
pub use olimexserial::OlimexSerial;

mod input_kind;
pub use input_kind::InputKind;
