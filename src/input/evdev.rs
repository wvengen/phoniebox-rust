use anyhow::Result;
use evdev::{Device, EventType, EventStream, InputEventKind, Key};

use crate::config;
use crate::input::{Input, Kid};

const DIGITS: [Key; 10] = [
  Key::KEY_0, Key::KEY_1, Key::KEY_2, Key::KEY_3, Key::KEY_4, Key::KEY_5, Key::KEY_6, Key::KEY_7, Key::KEY_8, Key::KEY_9
];

pub struct Evdev {
  stream: EventStream
}

impl Evdev {
  pub fn open(config: &config::Input) -> Result<Self> {
    let device = Device::open(&config.path)?;

    println!(
        "Opened input device \"{}\".",
        device.name().unwrap_or("unnamed device")
    );

    let stream = device.into_event_stream()?;
    return Ok(Self { stream });
  }
}

impl Input for Evdev {
  async fn next(&mut self) -> Result<Kid> {
    let mut kid = Kid::new();
    loop {
      match self.stream.next_event().await {
        Ok(ev) => {
          if ev.event_type() == EventType::KEY && ev.value() == 1 {
            match ev.kind() {
              InputEventKind::Key(Key::KEY_ENTER) => {
                return Ok(kid);
              }
              InputEventKind::Key(key) => {
                if let Some(digit) = DIGITS.iter().position(|&k| k == key) {
                  kid.push(char::from_digit(digit as u32, 10).unwrap());
                }
              }
              _ => ()
            }
          }
        }
        Err(e) => { return Err(e.into()); }
      }
    }
  }
}
