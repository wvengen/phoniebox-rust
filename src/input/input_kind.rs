use anyhow::{anyhow, Result};
use crate::input::{Input, Kid};
use crate::input::Evdev;
use crate::input::Pn532Serial;
use crate::config;

pub enum InputKind {
  Evdev(Evdev),
  Pn532Serial(Pn532Serial)
}

impl InputKind {
  pub async fn open(name: &str, config: &config::Input) -> Result<Self> {
    match name {
      "evdev" => Ok(InputKind::Evdev(Evdev::open(config)?)),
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
