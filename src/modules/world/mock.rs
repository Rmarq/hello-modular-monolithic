
use async_trait::async_trait;
use std::sync::RwLock;

use crate::modules::world::{
    application::WorldService,
    domain::{World, WorldError},
};

pub struct MockWorldService {
    worlds: RwLock<Vec<World>>,
}

impl MockWorldService {
    pub fn new() -> Self {
        Self {
            worlds: RwLock::new(vec![
                World {
                    id: 1,
                    text: "World".to_string(),
                },
                World {
                    id: 2,
                    text: "Universe".to_string(),
                },
                World {
                    id: 3,
                    text: "Rust".to_string(),
                },
            ]),
        }
    }
}

impl Default for MockWorldService {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl WorldService for MockWorldService {
    async fn get_all_worlds(&self) -> Result<Vec<World>, WorldError> {
        let worlds = self
            .worlds
            .read()
            .map_err(|_| WorldError::new("World collection lock poisoned"))?;

        Ok(worlds.clone())
    }

    async fn create_world(&self, text: String) -> Result<World, WorldError> {
        let mut worlds = self
            .worlds
            .write()
            .map_err(|_| WorldError::new("World collection lock poisoned"))?;

        let world = World {
            id: worlds.len() as u64 + 1,
            text,
        };

        worlds.push(world.clone());

        Ok(world)
    }
}
