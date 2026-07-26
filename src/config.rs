use serde::Deserialize;

#[derive(Debug, Default, Deserialize)]
pub struct Config {
    pub theme: Option<String>,
    pub line_numbers: Option<bool>,
    pub relative_numbers: Option<bool>,
    pub mouse: Option<bool>,
    pub autosave: Option<bool>,
    pub explorer_width: Option<u16>,
    pub header_height: Option<u16>,
    pub footer_height: Option<u16>,
    pub search_panel_width: Option<u16>,
    pub page_size: Option<u16>,
    pub show_hidden_files: Option<bool>,
}

impl Config {
    pub fn load_from_str(input: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(input)
    }
}
