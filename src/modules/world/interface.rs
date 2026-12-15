use async_trait::async_trait;

use crate::modules::world::domain::{World, WorldError};

/// Public interface exposed by the World module.
#[async_trait]
pub trait WorldService: Send + Sync {
    async fn get_all_worlds(&self) -> Result<Vec<World>, WorldError>;

    async fn create_world(&self, text: String) -> Result<World, WorldError>;
}