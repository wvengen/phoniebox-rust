use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[clap(version, author, about)]
pub(crate) struct Args {
  // Configuration filename
  #[clap(short = 'c', long = "config")]
  pub config_filename: PathBuf,

  // Evdev input device
  // TODO support multiple input device types
  #[clap(short = 'i', long = "input-device")]
  pub input_device: PathBuf,
}

pub(crate) fn parse_args() -> Args {
  Args::parse()
}