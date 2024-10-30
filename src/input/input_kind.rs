use anyhow::{anyhow, Result};
use crate::input::{Input, Kid};
use crate::input::Evdev;
use crate::input::Pn532Serial;

pub enum InputKind {
  Evdev(Evdev),
  Pn532Serial(Pn532Serial)
}

impl InputKind {
  pub async fn open(name: &str, path: &str) -> Result<Self> {
    match name {
      "evdev" => Ok(InputKind::Evdev(Evdev::open(std::path::Path::new(path))?)),
      "pn532serial" => Ok(InputKind::Pn532Serial(Pn532Serial::open(path, std::time::Duration::from_millis(10)).await?)),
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
