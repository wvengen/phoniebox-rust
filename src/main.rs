use anyhow::Result;
use rodio::{Decoder, OutputStream, Sink};
use std::fs::{File, read_dir};
use std::io::BufReader;
use std::time::Duration;
use std::path::Path;

use crate::input::{Input, Kid};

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

  let mut input = input::Evdev::open(Path::new("/dev/input/event3"))?;
  let mut reader = input::Pn532Serial::open("/dev/ttyS31", Duration::from_millis(50)).await?;

  tokio::join!(
    async {
      while let Ok(kid) = input.next().await {
        let _ = handle_event(&config, &sink, kid);
      }
    },
    async {
      while let Ok(kid) = reader.next().await {
        let _ = handle_event(&config, &sink, kid);
      }
    },
  );

  return Ok(());
}

fn handle_event(config: &config::Config, sink: &Sink, kid: Kid) -> Result<()> {
  println!("event kid {}", kid);
  if kid == 0 { return Ok(()); }
  if let Ok(mut album_it) = read_dir(&config.music_path) {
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
