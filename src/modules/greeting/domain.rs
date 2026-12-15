
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Greeting {
    id: u64,
    text: String,
}
impl Greeting {
    pub fn new(id: u64, text: String) -> Self {
        Self {id, text}
    }
}

#[derive(serde::Serialize, Debug, Clone)]
pub struct GreetingError {
    message: String,
}

impl GreetingError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl From<String> for GreetingError {
    fn from(message: String) -> Self {
        Self::new(message)
    }
}
