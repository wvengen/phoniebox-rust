use anyhow::{anyhow, Result};
use crate::input::{Input, Kid};
use crate::input::Evdev;
use crate::input::Pn532Serial;
use crate::config;

pub enum InputKind {
  #[cfg(feature = "evdev")]
  Evdev(Evdev),
  #[cfg(feature = "pn532")]
  Pn532Serial(Pn532Serial)
}

impl InputKind {
  pub async fn open(name: &str, config: &config::Input) -> Result<Self> {
    match name {
      #[cfg(feature = "evdev")]
      "evdev" => Ok(InputKind::Evdev(Evdev::open(config)?)),
      #[cfg(feature = "pn532")]
      "pn532serial" => Ok(InputKind::Pn532Serial(Pn532Serial::open(config).await?)),
      _ => Err(anyhow!("unknown input kind")) // TODO proper error
    }
  }
}

impl Input for InputKind {
  async fn next(&mut self) -> anyhow::Result<Kid> {
      match self {
        InputKind::Evdev(input) => input.next().await,
        InputKind::Pn532Serial(input) => input.next().await,
      }
  }
}
