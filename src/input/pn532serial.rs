use anyhow::{anyhow, Result};
use pn532::{Pn532, requests::SAMMode, Request};
use pn532::serialport::SerialPortInterface;
use std::time::Duration;

use crate::config;
use crate::input::{Input, Kid};

pub struct Pn532Serial {
  device: Pn532<SerialPortInterface, ()>,
}

impl Pn532Serial {
  pub async fn open(config: &config::Input) -> Result<Self> {
    let timeout = config.serial_timeout.unwrap_or(50);
    let serial = serialport::new(&config.path, 115200)
      .timeout(Duration::from_millis(timeout))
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
