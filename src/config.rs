use anyhow::Result;
use serde::Deserialize;
use std::fs::read_to_string;
use std::path::{Path, PathBuf};
use toml;
use indexmap::IndexMap;

use crate::input::Kid;

#[derive(Deserialize)]
pub struct Config {
  pub media: Media,
  pub input: IndexMap<String, Input>,
  pub actions: Actions,
}

#[derive(Deserialize)]
pub struct Media {
  pub path: PathBuf
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase", tag = "type")]
pub enum Input {
  #[cfg(feature = "evdev")]
  Evdev(InputEvdev),
  #[cfg(feature = "olimexserial")]
  OlimexSerial(InputOlimexSerial),
  #[cfg(feature = "pn532serial")]
  Pn532Serial(InputPn532Serial)
}

#[cfg(feature = "evdev")]
#[derive(Deserialize)]
pub struct InputEvdev {
  pub path: String,
  pub rescan_delay: Option<u16>,
  pub grab: Option<bool>
}

#[cfg(feature = "olimexserial")]
#[derive(Deserialize)]
pub struct InputOlimexSerial {
  pub path: String,
  pub serial_timeout: Option<u64>,
  pub scan_interval: Option<u16>,
  pub rescan_delay: Option<u16>
}

#[cfg(feature = "pn532serial")]
#[derive(Deserialize)]
pub struct InputPn532Serial {
  pub path: String,
  pub serial_timeout: Option<u64>
}

#[derive(Deserialize)]
pub struct Actions {
  pub actions: Vec<Action>
}

#[derive(Deserialize)]
pub struct Action {
  pub id: Kid,
  pub action: String,
  pub path: Option<String>,
  pub url: Option<String>,
  pub cmd: Option<String>
}

pub fn load_config(path: &Path) -> Result<Config> {
    let text = read_to_string(path)?;
    let config: Config = toml::from_str(&text)?;
    Ok(config)
}
