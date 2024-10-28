use anyhow::Result;
use pn532::{requests::SAMMode, Request};
use pn532::serialport::{ SerialPortInterface, SysTimer };
use std::time::Duration;

pub struct Pn532Serial {
  device: pn532::Pn532<SerialPortInterface, SysTimer, 32>,
  card_timeout: Duration
}

pub fn open(path: &str, serial_timeout: Duration, sam_timeout: Duration, card_timeout: Duration) -> Result<Pn532Serial> {
  let serial = serialport::new(path, 115200)
    .timeout(serial_timeout)
    .open()?;
  let interface = SerialPortInterface { port: serial };
  let timer = SysTimer::new();
  let mut device = pn532::Pn532::new(interface, timer);
  // required for serial
  device.interface.send_wakeup_message().unwrap();
  device.process(&Request::sam_configuration(SAMMode::Normal, false), 0, sam_timeout).unwrap();
  return Ok(Pn532Serial { device: device, card_timeout: card_timeout });
}

pub fn read(pn532: &mut Pn532Serial) -> Result<u128> {
  if let Ok(uid) = pn532.device.process(&Request::INLIST_ONE_ISO_A_TARGET, 7, pn532.card_timeout) {
    return Ok(u128::from_ne_bytes(uid.try_into().unwrap()));
  } else {
    return Ok(0);
  }
}
