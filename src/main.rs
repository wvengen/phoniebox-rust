use std::pin::Pin;

use anyhow::Result;
use futures::{Stream, StreamExt};
use tokio::sync::mpsc::Receiver;

mod cli;
mod input;
mod config;
mod actor;
use actor::Actor;

#[tokio::main]
async fn main() -> Result<()> {
  let args = cli::parse_args();
  let config = config::load_config(&args.config_filename)?;

  // inputs
  let mut rx = tokio_stream::StreamMap::new();
  for (name, input_config)in config.input {
    let input_rx = input::input_kind::open(&input_config).await?;
    rx.insert(name, channel_to_stream(input_rx));
  }

  // actors
  let mut actors: Vec<actor::ActorEnum> = vec![
    actor::ActorEnum::Music(actor::Music::open(&config.media)),
    actor::ActorEnum::Exec(actor::Exec::open()),
  ];

  loop {
    match rx.next().await {
      Some((dev, Ok(kid))) => {
        println!("\nEvent from {} with id {}", dev, kid);
        if kid.is_empty() { continue; }

        // locate kid in actions
        if let Some(action) = config.actions.actions.iter().find(|action| { action.id == kid }) {
          let mut handled = false;
          for actor in actors.iter_mut() {
            match actor.perform(action).await {
              Ok(actor_handled) => { handled |= actor_handled; }
              Err(e) => { println!("Action with id {} error: {}", kid, e); }
            }
          }
          if !handled {
            println!("Action with id {} found but not handled", kid);
          }
        // else see if we can find action by kid (e.g. file in music folder)
        } else {
          let mut handled = false;
          for actor in actors.iter_mut() {
            match actor.perform_by_kid(&kid).await {
              Ok(actor_handled) => { handled |= actor_handled; }
              Err(e) => { println!("Action with id {} error: {}", kid, e); }
            }
          }
          if !handled {
            println!("Action not found for id {}", kid);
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
