use anyhow::{anyhow, Result};
use tokio::sync::mpsc::Receiver;

use crate::input::{self, Kid};
use crate::config;

pub async fn open(name: &str, config: &config::Input) -> Result<Receiver<Result<Kid>>> {
  match name {
    #[cfg(feature = "evdev")]
    "evdev" => input::evdev::open(config),
    #[cfg(feature = "pn532")]
    "pn532serial" => input::pn532serial::open(config).await,
    #[cfg(feature = "serialport")]
    "olimexserial" => input::olimexserial::open(config).await,
    _ => Err(anyhow!("unknown input kind")) // TODO proper error
  }
}
