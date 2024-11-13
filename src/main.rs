use std::pin::Pin;

use anyhow::Result;
use futures::{Stream, StreamExt};
use tokio::sync::mpsc::Receiver;

mod cli;
mod input;
mod config;
mod actor;

#[tokio::main]
async fn main() -> Result<()> {
  let args = cli::parse_args();
  let config = config::load_config(&args.config_filename)?;

  // inputs
  let mut rx = tokio_stream::StreamMap::new();
  for (name, input_config)in config.input {
    let input_rx = input::input_kind::open(&input_config.kind, &input_config).await?;
    rx.insert(name, channel_to_stream(input_rx));
  }

  // actors
  let mut music = actor::Music::open(&config.media);

  loop {
    match rx.next().await {
      Some((dev, Ok(kid))) => {
        println!("\nevent from {}: id {}", dev, kid);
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
      Some((dev, Err(e))) => {
        println!("Input error from {}: {}", dev, e);
      }
      None => {
        println!("Received input event none"); // unexpected?
      }
    }
    println!("Main loop again");
  }
}

fn channel_to_stream(receiver: Receiver<Result<String>>) -> Pin<Box<dyn Stream<Item=Result<String>> + Send>> {
  let mut receiver = receiver;
  Box::pin(async_stream::stream! {
    while let Some(event) = receiver.recv().await {
      yield event;
    }
  }) as Pin<Box<dyn Stream<Item=Result<String>> + Send>>
}
