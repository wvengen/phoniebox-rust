use std::env;
use std::process::Command;

use anyhow::Result;
use crate::config;
use crate::actor::Actor;
use crate::input::Kid;

pub struct Exec { }

impl Exec {
  pub fn open() -> Self {
    Self { }
  }
}

impl Actor for Exec {
  // Perform action
  async fn perform(&mut self, action: &config::Action) -> Result<bool> {
    match action.action.as_str() {
      "exec" => self.action_exec(&action),
      _ => Ok(false)
    }
  }

  async fn perform_by_kid(&mut self, _: &Kid) -> Result<bool> {
    Ok(false) // not used here
  }
}

impl Exec {
  fn action_exec(&self, action: &config::Action) -> Result<bool> {
    let shell = env::var("SHELL")?;
    if let Some(cmd) = &action.cmd {
      Command::new(shell)
        .arg("-c")
        .arg(cmd)
        .spawn()?;
      Ok(true)
    } else {
      // TODO warning about missing cmd (though preferably config does this validation)
      Ok(false)
    }
  }
}
