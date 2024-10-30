mod input;
pub use input::{Input, Kid};

mod evdev;
pub use evdev::Evdev;

mod pn532serial;
pub use pn532serial::Pn532Serial;

pub enum InputKind {
  Evdev(Evdev),
  Pn532Serial(Pn532Serial)
}

impl Input for InputKind {
  async fn next(&mut self) -> anyhow::Result<Kid> {
      match self {
        InputKind::Evdev(input) => input.next().await,
        InputKind::Pn532Serial(input) => input.next().await,
      }
  }
}