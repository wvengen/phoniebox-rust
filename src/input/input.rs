use anyhow::Result;

// Event type, each combination of input and kid is a specific key/scan/...
pub type Kid = u128;

pub trait Input {
  fn get_pollfds(&mut self) -> Result<Vec<libc::pollfd>>;

  fn run<'evs: 'run, 'run>(&'run mut self) -> Result<(Kid, bool)>;
}