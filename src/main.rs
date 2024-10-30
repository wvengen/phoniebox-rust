use anyhow::Result;
use futures::stream::FuturesUnordered;
use rodio::{Decoder, OutputStream, Sink};
use std::fs::{File, read_dir};
use std::io::BufReader;
use std::time::Duration;
use std::path::Path;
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

  let mut input = input::Evdev::open(Path::new("/dev/input/event3"))?;
  let mut reader = input::Pn532Serial::open("/dev/ttyS31", Duration::from_millis(50)).await?;

  // inputs.push(InputKind::Evdev(Evdev::open(Path::new("/dev/input/event3"))?));
  // inputs.push(InputKind::Pn532Serial(Pn532Serial::open("/dev/ttyS31", Duration::from_millis(50)).await?));

  // let mut futures = vec![
  //   input.next(),
  //   reader.next()
  // ];

  // let mut set = JoinSet::new();
  // for fut in futures {
  //   set.spawn(fut);
  // }

  // let tasks = inputs.iter_mut().map(|i|tokio::spawn(async move { i.next().await })).collect::<futures::stream::FuturesUnordered<_>>();

  // let mut kinput = InputKind::Evdev(input);
  // let mut kreader = InputKind::Pn532Serial(reader);
  // let mut tasks = FuturesUnordered::new();
  //
  // tasks.push(kinput.next());
  // tasks.push(kreader.next());

  let mut inputs: Vec<InputKind> = vec![
    InputKind::Evdev(input),
    InputKind::Pn532Serial(reader)
  ];

  loop {
    let mut tasks: FuturesUnordered<_> = inputs.iter_mut().map(|i| { i.next() }).collect();
    while let Some(Ok(kid)) = tasks.next().await {
      let _ = handle_event(&config, &sink, kid);
    }
  }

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

/*
 * https://betterprogramming.pub/futuresunordered-an-efficient-way-to-manage-multiple-futures-in-rust-a24520abc3f6
 */