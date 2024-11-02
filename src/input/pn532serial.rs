use anyhow::{anyhow, Result};
use futures::{Stream, StreamExt};
use pn532::{Pn532, requests::SAMMode, Request};
use pn532::serialport::SerialPortInterface;
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::Duration;
use tokio_stream::wrappers::ReceiverStream;

use crate::config;
use crate::input::Kid;

pub struct Pn532Serial {
  stream: ReceiverStream<Result<Kid>>
}

impl Pn532Serial {
  pub async fn open(config: &config::Input) -> Result<Self> {
    let timeout = config.serial_timeout.unwrap_or(50);
    let serial = serialport::new(&config.path, 115200)
      .timeout(Duration::from_millis(timeout))
      .open()?;
    let interface = SerialPortInterface { port: serial };
    let mut device: Pn532<SerialPortInterface, (), 128> = pn532::Pn532::new_async(interface);
    // required for serial
    device.interface.send_wakeup_message().unwrap();

    if let Err(e) = device.process_async(&Request::sam_configuration(SAMMode::Normal, false), 0).await {
      return Err(anyhow!("{:?}", e));
    }

    // start read thread to workaround pn532 not supporting streams
    let (tx, rx) = tokio::sync::mpsc::channel(16);
    let stream = ReceiverStream::from(rx);
    tokio::spawn(async move {
      loop {
        let r = match device.process_async(&Request::INLIST_ONE_ISO_A_TARGET, 16).await {
          Ok(uid) => Ok(Kid::from(hex::encode(uid))),
          Err(e) => Err(anyhow!("{:?}", e))
        };
        if let Err(e) = tx.send(r).await {
          println!("pn532 channel error: {}", e);
        }
      }
    });

    return Ok(Self { stream });
  }
}

impl Stream for Pn532Serial {
  type Item = Result<Kid>;

  fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
    self.get_mut().stream.poll_next_unpin(cx)
  }
}
