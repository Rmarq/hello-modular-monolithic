use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Config {
    pub modules: ModulesConfig,
}

#[derive(Debug, Deserialize)]
pub struct ModulesConfig {
    pub world: ModuleConfig,
    pub greeting: ModuleConfig,
}

#[derive(Debug, Deserialize)]
pub struct ModuleConfig {
    pub implementation: Implementation,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Implementation {
    Real,
    Mock,
}

impl Config {
    pub fn load() -> Result<Self, Box<dyn std::error::Error>> {
        let content = std::fs::read_to_string("config.toml")?;
        let config = toml::from_str(&content)?;

        Ok(config)
    }
}