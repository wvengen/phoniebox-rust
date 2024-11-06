use std::pin::Pin;
use std::task::{Context, Poll};

use anyhow::{anyhow, Result};
use futures::{Stream, StreamExt};
use crate::input::Kid;
#[cfg(feature = "evdev")]
use crate::input::Evdev;
#[cfg(feature = "pn532")]
use crate::input::Pn532Serial;
#[cfg(feature = "serialport")]
use crate::input::OlimexSerial;
use crate::config;

pub enum InputKind {
  #[cfg(feature = "evdev")]
  Evdev(Evdev),
  #[cfg(feature = "pn532")]
  Pn532Serial(Pn532Serial),
  #[cfg(feature = "serialport")]
  OlimexSerial(OlimexSerial)
}

impl InputKind {
  pub async fn open(name: &str, config: &config::Input) -> Result<Self> {
    match name {
      #[cfg(feature = "evdev")]
      "evdev" => Ok(InputKind::Evdev(Evdev::open(config)?)),
      #[cfg(feature = "pn532")]
      "pn532serial" => Ok(InputKind::Pn532Serial(Pn532Serial::open(config).await?)),
      #[cfg(feature = "serialport")]
      "olimexserial" => Ok(InputKind::OlimexSerial(OlimexSerial::open(config).await?)),
      _ => Err(anyhow!("unknown input kind")) // TODO proper error
    }
  }
}

impl Stream for InputKind {
  type Item = Result<Kid>;

  fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
    match self.get_mut() {
      #[cfg(feature = "evdev")]
      InputKind::Evdev(input) => input.poll_next_unpin(cx),
      #[cfg(feature = "pn532")]
      InputKind::Pn532Serial(input) => input.poll_next_unpin(cx),
      #[cfg(feature = "serialport")]
      InputKind::OlimexSerial(input) => input.poll_next_unpin(cx)
    }
  }
}
