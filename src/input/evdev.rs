use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::{Duration, SystemTime};

use anyhow::Result;
use evdev::{Device, EventSummary, EventStream, KeyCode };
use futures::Stream;

use crate::config;
use crate::input::Kid;

const DIGITS: [KeyCode; 16] = [
  KeyCode::KEY_0, KeyCode::KEY_1, KeyCode::KEY_2, KeyCode::KEY_3, KeyCode::KEY_4, KeyCode::KEY_5, KeyCode::KEY_6, KeyCode::KEY_7, KeyCode::KEY_8, KeyCode::KEY_9,
  KeyCode::KEY_A, KeyCode::KEY_B, KeyCode::KEY_C, KeyCode::KEY_D, KeyCode::KEY_E, KeyCode::KEY_F
];

pub struct Evdev {
  stream: EventStream,
  kid: Kid,
  last_kid: Kid,
  last_at: SystemTime,
  rescan_delay: Duration // TODO Option<Duration>
}

impl Evdev {
  pub fn open(config: &config::Input) -> Result<Self> {
    let mut device = Device::open(&config.path)?;
    if config.grab.unwrap_or(false) { device.grab()?; }

    println!(
        "Opened input device \"{}\".",
        device.name().unwrap_or("unnamed device")
    );

    let stream = device.into_event_stream()?;
    return Ok(Self {
      stream,
      kid: Kid::new(),
      last_kid: Kid::new(),
      last_at: SystemTime::now(),
      rescan_delay: Duration::from_millis(config.rescan_delay.unwrap_or(500).into())
    });
  }
}

impl Stream for Evdev {
  type Item = Result<Kid>;

  fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
    let _self = self.get_mut();
    match _self.stream.poll_event(cx) {
      Poll::Ready(Ok(ev)) => {
        // Only handle pressed key events.
        match ev.destructure() {
          EventSummary::Key(_, KeyCode::KEY_ENTER, 1) => {
            // some devices keep sending the code when a card is present
            // require a period when this card was not detected for a new message
            if _self.kid != _self.last_kid || _self.last_at.elapsed()? > _self.rescan_delay {
              _self.last_kid = _self.kid.clone();
              _self.last_at = SystemTime::now();
              _self.kid.clear();
              return Poll::Ready(Some(Ok(_self.last_kid.clone())));
            } else {
              // ignore event, but register time
              _self.last_at = SystemTime::now();
              _self.kid.clear();
            }
          }
          EventSummary::Key(_, key, 1) => {
            if let Some(digit) = DIGITS.iter().position(|&k| k == key) {
              _self.kid.push(char::from_digit(digit as u32, 16).unwrap());
            }
          }
          _ => ()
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
