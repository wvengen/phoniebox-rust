use anyhow::Result;
use crate::config;
use crate::input::Kid;

mod actor;
pub use actor::Actor;

mod music;
pub use music::Music;

mod exec;
pub use exec::Exec;

pub enum ActorEnum {
  Music(Music),
  Exec(Exec)
}

impl Actor for ActorEnum {
  async fn perform(&mut self, action: &config::Action) -> Result<bool> {
    match self {
      ActorEnum::Music(a) => a.perform(&action).await,
      ActorEnum::Exec(a) => a.perform(&action).await
    }
  }

  async fn perform_by_kid(&mut self, kid: &Kid) -> anyhow::Result<bool> {
    match self {
      ActorEnum::Music(a) => a.perform_by_kid(&kid).await,
      ActorEnum::Exec(a) => a.perform_by_kid(&kid).await
    }
  }
}
