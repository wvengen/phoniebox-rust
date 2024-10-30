use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[clap(version, author, about)]
pub(crate) struct Args {
  // Configuration filename
  #[clap(short = 'c', long = "config")]
  pub config_filename: PathBuf,
}

pub(crate) fn parse_args() -> Args {
  Args::parse()
}