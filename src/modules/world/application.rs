
use async_trait::async_trait;

use crate::modules::world::domain::{World, WorldError};

/// Public interface exposed by the World module.
#[async_trait]
pub trait WorldService: Send + Sync {
    async fn get_all_worlds(&self) -> Result<Vec<World>, WorldError>;

    async fn create_world(&self, text: String) -> Result<World, WorldError>;
}

/// Real World service implementation.
///
/// The actual business logic and database persistence
/// will be implemented later.
pub struct WorldServiceImpl;

#[async_trait]
impl WorldService for WorldServiceImpl {
    async fn get_all_worlds(&self) -> Result<Vec<World>, WorldError> {
        panic!(
            "get_all_worlds() is not developed yet. \
             Please use the mock implementation."
        );
    }

    async fn create_world(&self, _text: String) -> Result<World, WorldError> {
        panic!(
            "create_world() is not developed yet. \
             Please use the mock implementation."
        );
    }
}
