use anyhow::Result;
use pn532::{Pn532, requests::SAMMode, Request, requests::BorrowedRequest};
use pn532::serialport::SerialPortInterface;
use std::time::Duration;
use std::pin::Pin;
use std::task::{Context, Poll};
use tokio_stream::Stream;
use core::future::Future;
use std::borrow::BorrowMut;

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

    device.process_async(&Request::sam_configuration(SAMMode::Normal, false), 0).await;
    return Ok(Self { device });
  }

  fn process_async<'a, T: Into<BorrowedRequest<'a>>>(&mut self, request: impl Into<BorrowedRequest<'a>>, response_len: usize) -> Box<impl Future<Output = Result<&[u8], pn532::Error<<SerialPortInterface as pn532::Interface>::Error>>> + use<'_, 'a, T, U>> {
    return 
      Box::new(
        self.device.process_async(request, response_len)
      );
  }
}

impl Stream for Pn532Serial {
  type Item = Result<u128>;

  fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
    // match Pin::new(&mut self.device).process_async(&Request::INLIST_ONE_ISO_A_TARGET, 16) {
    // let slf = std::ops::DerefMut::deref_mut(&mut self);
    Box::pin(
      match Future::poll(Pin::new(&mut self.process_async(&Request::INLIST_ONE_ISO_A_TARGET, 16)), cx) {
        Poll::Ready(x) => {

        }
        _ => () // TODO handle error
      }
    );

    cx.waker().wake_by_ref();
    return Poll::Pending;
  }
}


/*
pub fn read(pn532: &mut Pn532Serial) -> Result<u128> {
  if let Ok(uid) = pn532.device.process(&Request::INLIST_ONE_ISO_A_TARGET, 7, pn532.card_timeout) {
    return Ok(u128::from_ne_bytes(uid.try_into().unwrap()));
  } else {
    return Ok(0);
  }
}
*/
