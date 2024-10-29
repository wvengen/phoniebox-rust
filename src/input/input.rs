use anyhow::Result;

pub type Kid = u128;

pub trait Input {
  async fn next(&mut self) -> Result<Kid>;
}
