use anyhow::Result;
use serialport::SerialPort;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio_serial::{self, SerialPortBuilderExt, SerialStream};
use tokio::sync::mpsc::Receiver;
use std::time::{Duration, SystemTime};

use crate::config;
use crate::input::Kid;

// for examples on the use of tokio_serial, see
// - https://github.com/berkowski/tokio-serial/blob/master/examples/
// - https://www.reddit.com/r/rust/comments/176qrkz/comment/k4pn9t7/

pub async fn open(config: &config::InputOlimexSerial) -> Result<Receiver<Result<Kid>>> {
  let mut stream = tokio_serial::new(&config.path, 38400).open_native_async()?;
  let scan_interval = config.scan_interval.unwrap_or(500);
  let rescan_delay = Duration::from_millis(config.rescan_delay.unwrap_or(scan_interval + 100).into());
  // set serial timeout
  let serial_timeout = Duration::from_millis(config.serial_timeout.unwrap_or(50));
  stream.set_timeout(serial_timeout)?;
  // firmware version
  println!("olimexserial {}", command(&mut stream, "i").await?);
  // disable leds
  command(&mut stream, "ml0").await?;
  // disable eeprom read, we're only interested in the card id
  command(&mut stream, "e0").await?;
  // set scan interval
  command(&mut stream, &format!("mt{}", scan_interval)).await?;

  let (tx, rx) = tokio::sync::mpsc::channel::<Result<Kid>>(10);
  tokio::spawn(async move {
    let mut kid: Option<Kid> = None;
    let mut last_kid = String::new();
    let mut last_at = SystemTime::now();
    loop {
      let mut buffer = vec![0u8; 32];
      match stream.read(&mut buffer).await {
        Ok(size) => {
          if let Ok(data) = String::from_utf8(buffer) {
            let data = &data[0..size];
            for char in data.chars() {
              if char == '\r' || char == '\n' {
                if let Some(cur_kid) = kid {
                  // scan id receiving, and end of line: it is complete
                  if cur_kid != last_kid || last_at.elapsed().unwrap_or(rescan_delay) >= rescan_delay {
                    last_kid = cur_kid.clone();
                    let _ = tx.send(Ok(cur_kid.clone())).await;
                  }
                  last_at = SystemTime::now();
                  kid = None;
                }
              } else if let Some(cur_kid) = &mut kid {
                // scan id receiving: add character
                cur_kid.push(char);
              } else if char == '-' {
                // new scan starting
                kid = Some(Kid::new());
              }
            }
          }
        }
        Err(e) => {
          let _ = tx.send(Err(e.into())).await;
        }
      }
    }
  });

  return Ok(rx)
}

async fn command(stream: &mut SerialStream, command: &str) -> Result<String> {
  // println!("olimexserial tx: {}", command);
  stream.write(command.as_bytes()).await?;
  stream.write("\r".as_bytes()).await?;
  let mut single = vec![0u8; 1];
  let mut response = vec![];
  let mut firstline = true;
  loop {
    stream.read(&mut single).await?;
    // we're done when '>' appears
    if single[0] == 0x3e { break; }
    // ignore first line (echo), register following lines
    if firstline {
      if single[0] == 10 { firstline = false; }
    } else {
      response.push(single[0]);
    }
  }
  // strip trailing newline
  if response.last().unwrap_or(&0) == &10u8 { response.pop(); }
  if response.last().unwrap_or(&0) == &13u8 { response.pop(); }
  let sresponse = String::from_utf8(response)?;
  // println!("olimexserial rx: {}", sresponse);
  Ok(sresponse)
}
