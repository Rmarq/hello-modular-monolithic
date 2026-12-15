use async_trait::async_trait;

use crate::modules::greeting::domain::{Greeting, GreetingError};

/// Public interface exposed by the Greeting module.
#[async_trait]
pub trait GreetingServiceInterface: Send + Sync {
    async fn get_all_greetings(&self) -> Result<Vec<Greeting>, GreetingError>;

    async fn create_greeting(&self, text: String) -> Result<Greeting, GreetingError>;
}