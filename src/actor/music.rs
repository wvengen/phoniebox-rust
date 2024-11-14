use anyhow::Result;
use rodio::{Decoder, OutputStream, Sink};
use std::{fs::{read_dir, read_to_string, File}, io::BufReader, path::PathBuf};

use crate::config;
use crate::input::Kid;
use crate::actor::Actor;

pub struct Music {
  _stream: OutputStream,
  sink: Sink,
  path: PathBuf,
}

impl Music {
  pub fn open(config: &config::Media) -> Self {
    let (_stream, stream_handle) = OutputStream::try_default().unwrap();
    let sink = Sink::try_new(&stream_handle).unwrap();
    return Self { sink, _stream, path: config.path.clone() };
  }
}

impl Actor for Music {
  // Perform action
  fn perform(&mut self, action: &config::Action) -> Result<bool> {
    match action.action.as_str() {
      "stop" => self.action_stop(),
      "play" => self.action_play(&action),
      _ => Ok(false)
    }
  }

  // Play based on file in folder
  fn perform_by_kid(&mut self, kid: &Kid) -> Result<bool> {
    for subdir in read_dir(&self.path)? {
      let subdir= subdir?;
      let idpath = subdir.path().join("card.txt");
      if !idpath.is_file() { continue };
      if read_to_string(idpath)?.trim() == kid {
        self.sink.stop();
        self.enqueue_path(&subdir.file_name().into_string().unwrap())?;
        self.sink.play();
        return Ok(true);
      }
    }
    return Ok(false);
  }
}

impl Music {
  fn action_play(&mut self, config: &config::Action) -> Result<bool> {
    println!("music play {:?}", config.path);
    if let Some(path) = &config.path {
      self.sink.stop();
      self.enqueue_path(&path)?;
      self.sink.play();
      return Ok(true);
    } else {
      // TODO error, or validate on load?
      println!("Missing path for action with id {}", config.id);
      return Ok(true);
    }
  }

  fn action_stop(&mut self) -> Result<bool> {
    println!("music stop");
    self.sink.stop();
    return Ok(true);
  }

  fn enqueue_path(&mut self, path: &String) -> Result<()> {
    let fullpath = self.path.join(path);
    if fullpath.is_dir() {
      // enqueue all files in the directory
      // sorting needs extra step - stackoverflow.com/questions/40021882
      let mut songs: Vec<_> = read_dir(fullpath)?.filter_map(Result::ok).collect();
      songs.sort_by_key(|dir| dir.path());
      for song in songs {
        if !song.path().is_file() { continue; }
        if !is_music_file(&song.path())? { continue; }
        println!("Enqueuing {:?}", song.path());
        let file = BufReader::new(File::open(song.path())?);
        self.sink.append(Decoder::new(file)?);
      }
    } else {
      // enqueue single file
      println!("Enqueuing single file {:?}", fullpath);
      let file = BufReader::new(File::open(fullpath)?);
      self.sink.append(Decoder::new(file)?);
    }
    return Ok(());
  }
}

// recognized extensions
fn is_music_file(path: &PathBuf) -> Result<bool> {
  if let Some(ext) = path.extension() {
    if let Some(ext) = ext.to_str() {
      match ext.to_lowercase().as_str() {
        // note that this required rodio's symphonia-all feature
        "aac" => return Ok(true),
        "flac" => return Ok(true),
        "m4a" => return Ok(true),
        "mp3" => return Ok(true),
        "ogg" => return Ok(true),
        "wav" => return Ok(true),
        _ => ()
      }
    }
  }
  Ok(false)
}
