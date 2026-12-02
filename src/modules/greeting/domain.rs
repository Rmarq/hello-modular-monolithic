
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Greeting {
    pub id: u64,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct GreetingError {
    pub message: String,
}

impl GreetingError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}
