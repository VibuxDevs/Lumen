use serde::Deserialize;

#[derive(Debug, Default, Deserialize)]
pub struct Config {
    pub theme: Option<String>,
    pub line_numbers: Option<bool>,
    pub relative_numbers: Option<bool>,
    pub mouse: Option<bool>,
    pub autosave: Option<bool>,
}

impl Config {
    pub fn load_from_str(input: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(input)
    }
}
