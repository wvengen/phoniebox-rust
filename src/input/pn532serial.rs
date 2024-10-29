use anyhow::{anyhow, Result};
use pn532::{Pn532, requests::SAMMode, Request};
use pn532::serialport::SerialPortInterface;
use std::time::Duration;

use crate::input::{Input, Kid};

pub struct Pn532Serial {
  device: Pn532<SerialPortInterface, ()>,
}

impl Pn532Serial {
  pub async fn open(path: &str, serial_timeout: Duration) -> Result<Self> {
    let serial = serialport::new(path, 115200)
      .timeout(serial_timeout)
      .open()?;
    let interface = SerialPortInterface { port: serial };
    let mut device = pn532::Pn532::new_async(interface);
    // required for serial
    device.interface.send_wakeup_message().unwrap();

    if let Err(e) = device.process_async(&Request::sam_configuration(SAMMode::Normal, false), 0).await {
      return Err(anyhow!("{:?}", e));
    }
    return Ok(Self { device });
  }
}

impl Input for Pn532Serial {
  async fn next(&mut self) -> Result<Kid> {
    match self.device.process_async(&Request::INLIST_ONE_ISO_A_TARGET, 16).await {
      Ok(uid) => {
        return Ok(Kid::from_ne_bytes(uid.try_into().unwrap()));
      }
      Err(e) => { return Err(anyhow!("{:?}", e)); }
    }
  }
}
