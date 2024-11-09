use anyhow::Result;
use futures::Stream;
use serialport::SerialPort;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWriteExt, ReadBuf};
use tokio_serial::{self, SerialPortBuilderExt};
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::{Duration, SystemTime};

use crate::config;
use crate::input::Kid;

pub struct OlimexSerial {
  stream: tokio_serial::SerialStream,
  kid: Option<Kid>,
  last_kid: Kid,
  last_at: SystemTime,
  rescan_delay: Duration // TODO Option<Duration>
}

impl OlimexSerial {
  pub async fn open(config: &config::Input) -> Result<Self> {
    let stream= tokio_serial::new(&config.path, 38400).open_native_async()?;
    let scan_interval = config.scan_interval.unwrap_or(500);
    let rescan_delay = config.rescan_delay.unwrap_or(scan_interval + 100);
    let mut _self = Self {
      stream,
      kid: None,
      last_kid: Kid::new(),
      last_at: SystemTime::now(),
      rescan_delay: Duration::from_millis(rescan_delay.into())
    };
    // set serial timeout
    let serial_timeout = Duration::from_millis(config.serial_timeout.unwrap_or(50));
    _self.stream.set_timeout(serial_timeout)?;
    // firmware version
    println!("olimexserial {}", _self.command("i").await?);
    // disable leds
    _self.command("ml0").await?;
    // disable eeprom read, we're only interested in the card id
    _self.command("e0").await?;
    // set scan interval
    _self.command(&format!("mt{}", scan_interval)).await?;

    return Ok(_self);
  }

  async fn command(self: &mut Self, command: &str) -> Result<String> {
    // println!("olimexserial tx: {}", command);
    self.stream.write(command.as_bytes()).await?;
    self.stream.write("\r".as_bytes()).await?;
    let mut single = vec![0u8; 1];
    let mut response = vec![];
    let mut firstline = true;
    loop {
      self.stream.read(&mut single).await?;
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
}

impl Stream for OlimexSerial {
  type Item = Result<Kid>;

  fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
    let _self = self.get_mut();
    let stream = Pin::new(&mut _self.stream);
    // it's a bit dumb to create a readbuf each time, but I couldn't figure out how to
    // put both the ReadBuf _and_ its permanently borrowed buffer into the OlimexSerial struct
    let mut buffer = vec![0u8; 64];
    let mut readbuf = ReadBuf::new(&mut buffer);
    match stream.poll_read(cx, &mut readbuf) {
      Poll::Ready(Ok(_)) => {
        if let Ok(data) = String::from_utf8(readbuf.initialized().to_vec()) {
          let data = data.trim_end_matches('\0');
          for char in data.chars() {
            if char == '\r' || char == '\n' {
              if let Some(kid) = &mut _self.kid {
                // scan id receiving, and end of line: it is complete
                if *kid != _self.last_kid || _self.last_at.elapsed()? > _self.rescan_delay {
                  _self.last_kid = kid.clone();
                  _self.last_at = SystemTime::now();
                  let new_kid = kid.clone().to_lowercase();
                  _self.kid = None;
                  return Poll::Ready(Some(Ok(new_kid)));
                } else {
                  // ignore event, but register time
                  _self.last_at = SystemTime::now();
                  _self.kid = None;
                }
              }
            } else if let Some(kid) = &mut _self.kid {
              // scan id receiving: add character
              kid.push(char);
            } else if char == '-' {
              // new scan starting
              _self.kid = Some(Kid::new());
            }
          }
        }
        // poll again
        cx.waker().wake_by_ref();
        Poll::Pending
      },
      Poll::Ready(Err(e)) => Poll::Ready(Some(Err(e.into()))),
      Poll::Pending => Poll::Pending
    }
  }
}
