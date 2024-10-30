use anyhow::Result;
use futures::stream::FuturesUnordered;
use rodio::{Decoder, OutputStream, Sink};
use std::fs::{File, read_dir};
use std::io::BufReader;
use futures::StreamExt;

use crate::input::{Input, InputKind, Kid};

mod cli;
mod config;
mod input;

#[tokio::main]
async fn main() -> Result<()> {
  let args = cli::parse_args();
  let config = config::load_config(&args.config_filename)?;

  // Setup audio
  // TODO move to separate mod
  // TODO configure output
  let (_stream, stream_handle) = OutputStream::try_default().unwrap();
  let sink = Sink::try_new(&stream_handle).unwrap();

  let mut inputs: Vec<InputKind> = Vec::new();
  for (_, input_config)in config.input {
    inputs.push(InputKind::open(&input_config.kind, &input_config).await?);
  }

  loop {
    // I could not get the pn532 to work with streams, now using a custom Input trait,
    // and the unfortunate need to call next on all inputs after each event.
    let mut tasks: FuturesUnordered<_> = inputs.iter_mut().map(|i| { i.next() }).collect();
    while let Some(Ok(kid)) = tasks.next().await {
      let _ = handle_event(&config.media, &sink, kid);
    }
  }
}

fn handle_event(config: &config::Media, sink: &Sink, kid: Kid) -> Result<()> {
  println!("event kid {}", kid);
  if kid == 0 { return Ok(()); }
  if let Ok(mut album_it) = read_dir(&config.path) {
    for _ in 1..kid { album_it.next(); };
    if let Some(Ok(album)) = album_it.next() {
      sink.stop();
      for song in read_dir(album.path())? {
        let song = song?;
        println!("Enqueuing file {:?}", song.path());
        let file = BufReader::new(File::open(song.path())?);
        sink.append(Decoder::new(file)?);
      }
      sink.play();
    }
  }
  return Ok(());
}
