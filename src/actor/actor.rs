use anyhow::Result;
use crate::config;
use crate::input::Kid;

pub trait Actor {
  // perform action
  fn perform(&mut self, action: &config::Action) -> Result<bool>;

  // fallback to perform by kid configured e.g. by a file in a folder
  fn perform_by_kid(&mut self, kid: &Kid) -> Result<bool>;
}