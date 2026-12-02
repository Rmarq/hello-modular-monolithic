
use async_trait::async_trait;

use crate::modules::greeting::domain::{Greeting, GreetingError};

/// Public interface exposed by the Greeting module.
#[async_trait]
pub trait GreetingService: Send + Sync {
    async fn get_all_greetings(&self) -> Result<Vec<Greeting>, GreetingError>;

    async fn create_greeting(&self, text: String) -> Result<Greeting, GreetingError>;
}

/// Real Greeting service implementation.
///
/// The actual business logic and database persistence
/// will be implemented later.
pub struct GreetingServiceImpl;

#[async_trait]
impl GreetingService for GreetingServiceImpl {
    async fn get_all_greetings(&self) -> Result<Vec<Greeting>, GreetingError> {
        panic!(
            "get_all_greetings() is not developed yet. \
             Please use the mock implementation."
        );
    }

    async fn create_greeting(&self, _text: String) -> Result<Greeting, GreetingError> {
        panic!(
            "create_greeting() is not developed yet. \
             Please use the mock implementation."
        );
    }
}
