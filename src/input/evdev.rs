use std::pin::Pin;
use std::task::{Context, Poll};

use anyhow::Result;
use evdev::{Device, EventType, EventStream, InputEventKind, Key};
use futures::{Stream, StreamExt};

use crate::config;
use crate::input::Kid;

const DIGITS: [Key; 10] = [
  Key::KEY_0, Key::KEY_1, Key::KEY_2, Key::KEY_3, Key::KEY_4, Key::KEY_5, Key::KEY_6, Key::KEY_7, Key::KEY_8, Key::KEY_9
];

pub struct Evdev {
  stream: EventStream,
  kid: Kid
}

impl Evdev {
  pub fn open(config: &config::Input) -> Result<Self> {
    let device = Device::open(&config.path)?;

    println!(
        "Opened input device \"{}\".",
        device.name().unwrap_or("unnamed device")
    );

    let stream = device.into_event_stream()?;
    return Ok(Self { stream, kid: Kid::new() });
  }
}

impl Stream for Evdev {
  type Item = Result<Kid>;

  fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
    let _self = self.get_mut();
    match _self.stream.poll_event(cx) {
      Poll::Ready(Ok(ev)) => {
        // Only handle pressed key events.
        if ev.event_type() == EventType::KEY && ev.value() == 1 {
          match ev.kind() {
            InputEventKind::Key(Key::KEY_ENTER) => {
              let kid = _self.kid.clone();
              _self.kid.clear();
              return Poll::Ready(Some(Ok(kid)));
            }
            InputEventKind::Key(key) => {
              if let Some(digit) = DIGITS.iter().position(|&k| k == key) {
                _self.kid.push(char::from_digit(digit as u32, 10).unwrap());
              }
            }
            _ => ()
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
