use dirs::home_dir;
use std::fs;
use anyhow::Result;

pub fn load_token() -> Result<String> {
    let path = home_dir().unwrap().join(".ghm/config.toml");
    let contents = fs::read_to_string(path)?;
    let config: toml::Value = toml::from_str(&contents)?;
    Ok(config["token"].as_str().unwrap().to_string())
}
