
use async_trait::async_trait;

use super::super::domain::{Greeting, GreetingError};
use super::super::GreetingServiceInterface;

/// Real Greeting service implementation.
///
/// The actual business logic and database persistence
/// will be implemented later.
pub struct GreetingServiceImpl;

#[async_trait]
impl GreetingServiceInterface for GreetingServiceImpl {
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
