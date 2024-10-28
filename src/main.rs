use anyhow::Result;
use rodio::{ Decoder, OutputStream, Sink };
use std::fs::{File, read_dir};
use std::io::BufReader;
use std::time::Duration;
use std::path::Path;
use evdev::{Device, EventType, InputEventKind, Key};
use tokio_stream::StreamExt;
mod cli;
mod config;
mod input;

use pn532::{requests::SAMMode, Request};
use pn532::serialport::SerialPortInterface;

const DIGITS: [Key; 10] = [
  Key::KEY_0, Key::KEY_1, Key::KEY_2, Key::KEY_3, Key::KEY_4, Key::KEY_5, Key::KEY_6, Key::KEY_7, Key::KEY_8, Key::KEY_9
];

#[tokio::main]
async fn main() -> Result<()> {
  let args = cli::parse_args();
  let config = config::load_config(&args.config_filename)?;

  // Setup audio
  // TODO move to separate mod
  // TODO configure output
  let (_stream, stream_handle) = OutputStream::try_default().unwrap();
  let sink = Sink::try_new(&stream_handle).unwrap();

  // evdev tokio attempt
  // let input= Device::open("/dev/input/event3")?;
  // let mut stream = input.into_event_stream()?;
  let mut input = input::Evdev::open(Path::new("/dev/input/event3"))?;

  // pn532 tokio attempt
  // let serial = serialport::new("/dev/ttyS30", 115200)
  //   .timeout(Duration::from_millis(10))
  //   .open()?;
  // let interface = SerialPortInterface { port: serial };
  // let mut rfid: pn532::Pn532<SerialPortInterface, (), 128> = pn532::Pn532::new_async(interface);
  // required for serial
  // rfid.interface.send_wakeup_message().unwrap();
  // let _ = rfid.process_async(&Request::sam_configuration(SAMMode::Normal, false), 0).await;

  println!("starting async(?) loop");

  tokio::join!(
    async {
      while let Some(Ok(kid)) = input.next().await {
        let _ = handle_event(&config, &sink, kid); // TODO handle error
      }
    },
    async {
      // while let ok(uid) = rfid.process_async(&request::inlist_one_iso_a_target, 16).await {
      //   handle_event(&config, &sink, u128::from_ne_bytes(uid.try_into().unwrap()))
      // }
    },
  );

  println!("hihi past async loop");

  // Forever handle input events
  //let mut input = input::evdev::open(&args.input_device)?;
  /*
  let mut input = input::pn532serial::open("/dev/ttyUSB0", Duration::from_millis(500), Duration::from_millis(50), Duration::from_millis(1000))?;
  loop {
    if let Ok(uid) = input::pn532serial::read(&mut input) {
      println!("Got uid: {}", uid);
      if uid == 0 { continue; }

    }
  }
  */

  return Ok(());
}

fn handle_event(config: &config::Config, sink: &Sink, kid: u128) -> Result<()> {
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
