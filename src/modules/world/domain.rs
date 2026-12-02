
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct World {
    pub id: u64,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct WorldError {
    pub message: String,
}

impl WorldError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl From<String> for WorldError {
    fn from(message: String) -> Self {
        Self::new(message)
    }
}
