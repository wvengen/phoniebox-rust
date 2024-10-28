use anyhow::Result;
use evdev::{Device, EventType, InputEventKind, Key};
use std::path::Path;

const DIGITS: [Key; 10] = [
  Key::KEY_0, Key::KEY_1, Key::KEY_2, Key::KEY_3, Key::KEY_4, Key::KEY_5, Key::KEY_6, Key::KEY_7, Key::KEY_8, Key::KEY_9
];

pub struct Evdev {
  device: Device,
}

pub fn open(path: &Path) -> Result<Evdev> {
  let device = Device::open(&path)?;

  println!(
      "Opened input device \"{}\".",
      device.name().unwrap_or("unnamed device")
  );

  return Ok(Evdev { device: device });
}

pub fn read(evdev: &mut Evdev) -> Result<u128> {
  let mut uid: u128 = 0;

  loop {
    for event in evdev.device.fetch_events()? {
      // Only handle pressed key events.
      if event.event_type() != EventType::KEY || event.value() == 1 {
          continue;
      }

      match event.kind() {
        InputEventKind::Key(Key::KEY_ENTER) => {
          return Ok(uid);
        }
        InputEventKind::Key(key) => {
          if let Some(digit) = DIGITS.iter().position(|&k| k == key) {
            uid = uid * 10 + (digit as u128);
          }
        }
        _ => ()
      }
    }
  }

  //return Ok(0);
}
