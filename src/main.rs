use anyhow::Result;
use futures::stream::FuturesUnordered;
use futures::StreamExt;

use crate::input::InputKind;
use crate::actor::Music;

mod cli;
mod config;
mod input;
mod actor;

#[tokio::main]
async fn main() -> Result<()> {
  let args = cli::parse_args();
  let config = config::load_config(&args.config_filename)?;

  // inputs
  let mut inputs: Vec<InputKind> = Vec::new();
  for (_, input_config)in config.input {
    inputs.push(InputKind::open(&input_config.kind, &input_config).await?);
  }
  // actors
  let mut music = Music::open(&config.media);

  // main loop
  loop {
    let mut tasks: FuturesUnordered<_> = inputs.iter_mut().map(|i| { i.next() }).collect();
    while let Some(event) = tasks.next().await {
      match event {
        Some(Ok(kid)) => {
          println!("\nevent kid {}", kid);
          if kid.is_empty() { continue; }

          // locate kid in actions
          if let Some(action) = config.actions.actions.iter().find(|action| { action.id == kid }) {
            match music.perform(action) {
              Ok(true) => (),
              Ok(false) => println!("Action with id {} found but not handled", kid),
              Err(e) => println!("Action with id {} error: {}", kid, e)
            }
          // else see if it can be found in the music folder
          } else {
            match music.perform_by_kid(&kid) {
              Ok(true) => (),
              Ok(false) => println!("Action not found for id {}", kid),
              Err(e) => println!("Action with id {} error: {}", kid, e)
            }
          }
        }
        Some(Err(e)) => {
          println!("Input error: {}", e);
        }
        None => {
          println!("Received input event none"); // unexpected?
        }
      }
    }
    println!("Main loop again")
  }
}
