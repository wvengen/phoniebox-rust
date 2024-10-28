use anyhow::Result;
use evdev::{Device, EventType, EventStream, InputEventKind, Key};
use std::path::Path;
use std::pin::Pin;
use std::task::{Context, Poll};
use tokio_stream::Stream;

use crate::input::Kid;

const DIGITS: [Key; 10] = [
  Key::KEY_0, Key::KEY_1, Key::KEY_2, Key::KEY_3, Key::KEY_4, Key::KEY_5, Key::KEY_6, Key::KEY_7, Key::KEY_8, Key::KEY_9
];

pub struct Evdev {
  stream: EventStream,
  kid: Kid
}

impl Evdev {
  pub fn open(path: &Path) -> Result<Self> {
    let device = Device::open(&path)?;

    println!(
        "Opened input device \"{}\".",
        device.name().unwrap_or("unnamed device")
    );

    let stream = device.into_event_stream()?;
    return Ok(Self { stream, kid: 0 });
  }
}

impl Stream for Evdev {
  type Item = Result<u128>;

  fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
    match Pin::new(&mut self.stream).poll_event(cx) {
      Poll::Ready(Ok(ev)) => {
        // Only handle pressed key events.
        if ev.event_type() == EventType::KEY && ev.value() == 1 {
          match ev.kind() {
            InputEventKind::Key(Key::KEY_ENTER) => {
              let kid = self.kid;
              self.kid = 0;
              return Poll::Ready(Some(Ok(kid)));
            }
            InputEventKind::Key(key) => {
              if let Some(digit) = DIGITS.iter().position(|&k| k == key) {
                self.kid = self.kid * 10 + (digit as u128);
              }
            }
            _ => ()
          }
        }
      }
      // TODO don't silently treat erors as pending
      _ => ()
    }
    cx.waker().wake_by_ref();
    return Poll::Pending;
  }
}
