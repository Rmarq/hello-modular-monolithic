
use async_trait::async_trait;
use std::sync::RwLock;

use crate::modules::greeting::{
    interface::GreetingServiceInterface,
    domain::{Greeting, GreetingError},
};

pub struct MockGreetingService {
    greetings: RwLock<Vec<Greeting>>,
}

impl MockGreetingService {
    pub fn new() -> Self {
        Self {
            greetings: RwLock::new(vec![
                Greeting::new(1, "Hello".to_string()),
                Greeting::new(2, "Greetings".to_string()),
                Greeting::new(3, "Wesh wesh".to_string()),
            ]),
        }
    }
}

impl Default for MockGreetingService {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl GreetingServiceInterface for MockGreetingService {
    async fn get_all_greetings(&self) -> Result<Vec<Greeting>, GreetingError> {
        let greetings = self.greetings.read()
            .map_err(|_| GreetingError::new("Greeting collection lock poisoned"))?;

        Ok(greetings.clone())
    }

    async fn create_greeting(&self, text: String) -> Result<Greeting, GreetingError> {
        let mut greetings = self.greetings.write()
            .map_err(|_| GreetingError::new("Greeting collection lock poisoned"))?;

        let greeting = Greeting::new(greetings.len() as u64 + 1, text);

        greetings.push(greeting.clone());

        Ok(greeting)
    }
}
