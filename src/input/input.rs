use anyhow::Result;

pub type Kid = String;

pub trait Input {
  async fn next(&mut self) -> Result<Kid>;
}
