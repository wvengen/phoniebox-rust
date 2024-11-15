use std::time::{Duration, SystemTime};

use anyhow::Result;
use evdev::{Device, EventSummary, KeyCode};
use tokio::sync::mpsc::Receiver;

use crate::config;
use crate::input::Kid;

const DIGITS: [KeyCode; 16] = [
  KeyCode::KEY_0, KeyCode::KEY_1, KeyCode::KEY_2, KeyCode::KEY_3, KeyCode::KEY_4, KeyCode::KEY_5, KeyCode::KEY_6, KeyCode::KEY_7, KeyCode::KEY_8, KeyCode::KEY_9,
  KeyCode::KEY_A, KeyCode::KEY_B, KeyCode::KEY_C, KeyCode::KEY_D, KeyCode::KEY_E, KeyCode::KEY_F
];

pub fn open(config: &config::InputEvdev) -> Result<Receiver<Result<Kid>>> {
  let mut device = Device::open(&config.path)?;
  if config.grab.unwrap_or(false) { device.grab()?; }

  println!(
      "Opened input device \"{}\".",
      device.name().unwrap_or("unnamed device")
  );

  let rescan_delay = Duration::from_millis(config.rescan_delay.unwrap_or(500).into());

  let mut stream = device.into_event_stream()?;
  let (tx, rx) = tokio::sync::mpsc::channel::<Result<Kid>>(10);
  tokio::spawn(async move {
    let mut kid = String::new();
    let mut last_kid = String::new();
    let mut last_at = SystemTime::now();
    loop {
      match stream.next_event().await {
        Ok(event) => {
          match event.destructure() {
            EventSummary::Key(_, KeyCode::KEY_ENTER, 1) => {
              if !kid.is_empty() {
                if kid != last_kid || last_at.elapsed().unwrap_or(rescan_delay) >= rescan_delay {
                  last_kid = kid.clone();
                  let _ = tx.send(Ok(kid.clone())).await;
                }
                last_at = SystemTime::now();
                kid.clear();
              }
            }
            evdev::EventSummary::Key(_, key, 1) => {
              if let Some(digit) = DIGITS.iter().position(|&k| k == key) {
                kid.push(char::from_digit(digit as u32, 16).unwrap());
              }
            }
            _ => ()
          }
        },
        Err(e) => {
          let _ = tx.send(Err(e.into())).await;
        }
      }
    }
  });

  Ok(rx)
}
