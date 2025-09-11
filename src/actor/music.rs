use anyhow::Result;
use rodio::{Decoder, OutputStream, Sink};
#[cfg(feature = "http")]
use stream_download::{http::{HttpStream, reqwest::Client}, Settings, source::SourceStream, StreamDownload};
#[cfg(feature = "http")]
use stream_download::storage::{bounded::BoundedStorageProvider, memory::MemoryStorageProvider};
use std::{fs::{read_dir, read_to_string, File}, io::BufReader, num::NonZeroUsize, path::PathBuf};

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
  async fn perform(&mut self, action: &config::Action) -> Result<bool> {
    match action.action.as_str() {
      "stop" => self.action_stop().await,
      "play" => self.action_play(&action).await,
      _ => Ok(false)
    }
  }

  // Play based on file in folder
  async fn perform_by_kid(&mut self, kid: &Kid) -> Result<bool> {
    for subdir in read_dir(&self.path)? {
      let subdir= subdir?;
      let idpath = subdir.path().join("card.txt");
      if !idpath.is_file() { continue };
      if read_to_string(idpath)?.trim() == kid {
        self.sink.stop();
        self.enqueue_path(&subdir.file_name().into_string().unwrap()).await?;
        self.sink.play();
        return Ok(true);
      }
    }
    return Ok(false);
  }
}

impl Music {
  async fn action_play(&mut self, config: &config::Action) -> Result<bool> {
    if let Some(path) = &config.path {
      self.sink.stop();
      self.enqueue_path(&path).await?;
      self.sink.play();
      return Ok(true);
    }
    #[cfg(feature = "http")] {
      if let Some(url) = &config.url {
        self.sink.stop();
        self.enqueue_url(&url).await?;
        self.sink.play();
        return Ok(true);
      }
    }
    #[cfg(not(feature = "http"))] {
      if let Some(_url) = &config.url {
        println!("http support not compiled in");
        return Ok(false);
      }
    }
    // TODO error, or validate on load?
    println!("Missing path or url for action with id {}", config.id);
    return Ok(true);
  }

  async fn action_stop(&mut self) -> Result<bool> {
    println!("music stop");
    self.sink.stop();
    return Ok(true);
  }

  async fn enqueue_path(&mut self, path: &String) -> Result<()> {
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

  #[cfg(feature = "http")]
  async fn enqueue_url(&mut self, url: &String) -> Result<()> {
    let mut response = HttpStream::<Client>::create(url.parse()?).await?;

    #[cfg(feature = "rss")] {
      // if RSS, get first item
      if let Some(ct) = response.content_type() {
        if ct.r#type == "application" && ct.subtype == "rss" {
          let reader = StreamDownload::from_stream( response, MemoryStorageProvider, Settings::default()).await?;
          let stream = BufReader::new(reader);
          let ch = rss::Channel::read_from(stream)?;
          // TODO avoid unwrap but  return proper error
          let url2 = ch.items().first().unwrap().enclosure().unwrap().url();
          response = HttpStream::<Client>::create(url2.parse()?).await?;
        }
      }
    }

    // play media file
    let storage=  BoundedStorageProvider::new(MemoryStorageProvider, NonZeroUsize::new(512 * 1024).unwrap());
    let reader = StreamDownload::from_stream( response, storage, Settings::default()).await?;
    let stream = BufReader::new(reader);
    self.sink.append(Decoder::new(stream)?);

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
