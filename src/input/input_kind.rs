use anyhow::Result;
use tokio::sync::mpsc::Receiver;

use crate::input::{self, Kid};
use crate::config;

pub async fn open(config: &config::Input) -> Result<Receiver<Result<Kid>>> {
  match config {
    #[cfg(feature = "evdev")]
    config::Input::Evdev(config) => input::evdev::open(config),
    #[cfg(feature = "pn532serial")]
    config::Input::Pn532Serial(config) => input::pn532serial::open(config).await,
    #[cfg(feature = "olimexserial")]
    config::Input::OlimexSerial(config) => input::olimexserial::open(config).await
  }
}
