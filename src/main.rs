use anyhow::Result;
use rodio::{ Decoder, OutputStream, Sink };
use std::fs::{File, read_dir};
use std::io::BufReader;
use std::time::Duration;
mod cli;
mod config;
mod input;

fn main() -> Result<()> {
  let args = cli::parse_args();
  let config = config::load_config(&args.config_filename)?;

  // Setup audio
  // TODO move to separate mod
  // TODO configure output
  let (_stream, stream_handle) = OutputStream::try_default().unwrap();
  let sink =Sink::try_new(&stream_handle).unwrap();
  // don't quit until all music has been played (for now, probably remove later)
  sink.sleep_until_end();

  // Forever handle input events
  //let mut input = input::evdev::open(&args.input_device)?;
  let mut input = input::pn532serial::open("/dev/ttyUSB0", Duration::from_millis(500), Duration::from_millis(50), Duration::from_millis(1000))?;
  loop {
    if let Ok(uid) = input::pn532serial::read(&mut input) {
      println!("Got uid: {}", uid);
      if uid == 0 { continue; }
      if let Ok(mut album_it) = read_dir(&config.music_path) {
        for _ in 1..uid { album_it.next(); };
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
    }
  }

  //return Ok(());
}
