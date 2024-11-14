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
pub struct Input {
  pub kind: String, // TODO try to use type here
  pub path: String,
  pub rescan_delay: Option<u16>,
  #[warn(dead_code)] // only used with evdev feature
  pub grab: Option<bool>,
  #[warn(dead_code)] // only used with serialport feature
  pub serial_timeout: Option<u64>,
  #[warn(dead_code)] // only used with olimexserial feature
  pub scan_interval: Option<u16>,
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
  pub cmd: Option<String>
}

pub fn load_config(path: &Path) -> Result<Config> {
    let text = read_to_string(path)?;
    let config: Config = toml::from_str(&text)?;
    Ok(config)
}
