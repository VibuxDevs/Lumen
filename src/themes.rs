use ratatui::style::Color;
use serde::Deserialize;

#[derive(Debug, Clone)]
pub struct Theme {
    pub name: String,
    pub palette: ColorPalette,
}

#[derive(Debug, Clone)]
pub struct ColorPalette {
    pub bg: Color,
    pub fg: Color,
    pub accent: Color,
    pub accent2: Color,
    pub title_bg: Color,
    pub title_fg: Color,
    pub status_bg: Color,
    pub status_fg: Color,
    pub line_num: Color,
    pub search_highlight: Color,
    pub selection: Color,
    pub gutter_bg: Color,
    pub modified: Color,
    pub shortcut_key: Color,
    pub border: Color,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum ColorDef {
    Rgb { r: u8, g: u8, b: u8 },
    Named(String),
}

impl ColorDef {
    pub fn to_color(&self) -> Color {
        match self {
            ColorDef::Rgb { r, g, b } => Color::Rgb(*r, *g, *b),
            ColorDef::Named(name) => match name.to_lowercase().as_str() {
                "black" => Color::Black,
                "red" => Color::Red,
                "green" => Color::Green,
                "yellow" => Color::Yellow,
                "blue" => Color::Blue,
                "magenta" => Color::Magenta,
                "cyan" => Color::Cyan,
                "white" => Color::White,
                "darkgray" | "dark_grey" | "gray" | "grey" => Color::DarkGray,
                "lightred" | "light_red" => Color::LightRed,
                "lightgreen" | "light_green" => Color::LightGreen,
                "lightyellow" | "light_yellow" => Color::LightYellow,
                "lightblue" | "light_blue" => Color::LightBlue,
                "lightmagenta" | "light_magenta" => Color::LightMagenta,
                "lightcyan" | "light_cyan" => Color::LightCyan,
                _ => Color::Gray,
            },
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
struct ThemeFile {
    name: Option<String>,
    bg: ColorDef,
    fg: ColorDef,
    accent: ColorDef,
    accent2: ColorDef,
    title_bg: ColorDef,
    title_fg: ColorDef,
    status_bg: ColorDef,
    status_fg: ColorDef,
    line_num: ColorDef,
    search_highlight: ColorDef,
    selection: ColorDef,
    gutter_bg: ColorDef,
    modified: ColorDef,
    shortcut_key: ColorDef,
    border: ColorDef,
}

impl ThemeFile {
    fn to_palette(&self) -> ColorPalette {
        ColorPalette {
            bg: self.bg.to_color(),
            fg: self.fg.to_color(),
            accent: self.accent.to_color(),
            accent2: self.accent2.to_color(),
            title_bg: self.title_bg.to_color(),
            title_fg: self.title_fg.to_color(),
            status_bg: self.status_bg.to_color(),
            status_fg: self.status_fg.to_color(),
            line_num: self.line_num.to_color(),
            search_highlight: self.search_highlight.to_color(),
            selection: self.selection.to_color(),
            gutter_bg: self.gutter_bg.to_color(),
            modified: self.modified.to_color(),
            shortcut_key: self.shortcut_key.to_color(),
            border: self.border.to_color(),
        }
    }
}

impl Theme {
    pub fn all_names() -> Vec<&'static str> {
        vec![
            "midnight",
            "solarized-dark",
            "solarized-light",
            "dracula",
            "nord",
            "gruvbox",
            "catppuccin",
        ]
    }

    pub fn parse_name(name: &str) -> Self {
        let palette = match name.to_lowercase().as_str() {
            "solarized-dark" => Self::solarized_dark_palette(),
            "solarized-light" => Self::solarized_light_palette(),
            "dracula" => Self::dracula_palette(),
            "nord" => Self::nord_palette(),
            "gruvbox" => Self::gruvbox_palette(),
            "catppuccin" => Self::catppuccin_palette(),
            _ => Self::midnight_palette(),
        };
        Theme {
            name: name.to_string(),
            palette,
        }
    }

    pub fn load_from_str(input: &str, fallback_name: &str) -> Result<Self, toml::de::Error> {
        let file: ThemeFile = toml::from_str(input)?;
        let palette = file.to_palette();
        let name = file.name.unwrap_or_else(|| fallback_name.to_string());
        Ok(Theme {
            name,
            palette,
        })
    }

    pub fn load_from_dir(dir: &std::path::Path) -> Vec<Self> {
        let mut themes = Vec::new();
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|e| e.to_str()) == Some("toml") {
                    if let Ok(contents) = std::fs::read_to_string(&path) {
                        let stem = path.file_stem()
                            .and_then(|s| s.to_str())
                            .unwrap_or("unknown");
                        if let Ok(theme) = Theme::load_from_str(&contents, stem) {
                            themes.push(theme);
                        }
                    }
                }
            }
        }
        themes
    }

    pub fn load_all(home_dir: &str) -> Vec<Self> {
        let mut themes: Vec<Self> = Self::all_names()
            .into_iter()
            .map(|name| Self::parse_name(name))
            .collect();

        let themes_dir = std::path::Path::new(home_dir).join(".config/lumen/themes");
        let custom_themes = Self::load_from_dir(&themes_dir);
        for custom in custom_themes {
            if !themes.iter().any(|t| t.name == custom.name) {
                themes.push(custom);
            }
        }

        themes
    }

    pub fn find<'a>(themes: &'a [Self], name: &str) -> Option<&'a Self> {
        themes.iter().find(|t| t.name.eq_ignore_ascii_case(name))
    }

    fn midnight_palette() -> ColorPalette {
        ColorPalette {
            bg: Color::Rgb(15, 15, 30),
            fg: Color::Rgb(200, 200, 220),
            accent: Color::Cyan,
            accent2: Color::LightCyan,
            title_bg: Color::Rgb(25, 25, 50),
            title_fg: Color::Cyan,
            status_bg: Color::Rgb(25, 25, 50),
            status_fg: Color::LightBlue,
            line_num: Color::Rgb(80, 80, 110),
            search_highlight: Color::Rgb(255, 200, 50),
            selection: Color::Rgb(60, 60, 100),
            gutter_bg: Color::Rgb(20, 20, 40),
            modified: Color::LightRed,
            shortcut_key: Color::Yellow,
            border: Color::Rgb(60, 60, 90),
        }
    }

    fn solarized_dark_palette() -> ColorPalette {
        ColorPalette {
            bg: Color::Rgb(0, 43, 54),
            fg: Color::Rgb(203, 213, 220),
            accent: Color::Rgb(38, 139, 210),
            accent2: Color::Rgb(42, 161, 152),
            title_bg: Color::Rgb(7, 54, 66),
            title_fg: Color::Rgb(38, 139, 210),
            status_bg: Color::Rgb(7, 54, 66),
            status_fg: Color::Rgb(147, 161, 161),
            line_num: Color::Rgb(88, 110, 117),
            search_highlight: Color::Rgb(255, 213, 0),
            selection: Color::Rgb(7, 54, 66),
            gutter_bg: Color::Rgb(0, 35, 45),
            modified: Color::Rgb(203, 75, 22),
            shortcut_key: Color::Rgb(181, 137, 0),
            border: Color::Rgb(88, 110, 117),
        }
    }

    fn solarized_light_palette() -> ColorPalette {
        ColorPalette {
            bg: Color::Rgb(253, 246, 227),
            fg: Color::Rgb(101, 123, 131),
            accent: Color::Rgb(38, 139, 210),
            accent2: Color::Rgb(42, 161, 152),
            title_bg: Color::Rgb(238, 232, 213),
            title_fg: Color::Rgb(38, 139, 210),
            status_bg: Color::Rgb(238, 232, 213),
            status_fg: Color::Rgb(147, 161, 161),
            line_num: Color::Rgb(147, 161, 161),
            search_highlight: Color::Rgb(255, 213, 0),
            selection: Color::Rgb(238, 232, 213),
            gutter_bg: Color::Rgb(244, 238, 220),
            modified: Color::Rgb(203, 75, 22),
            shortcut_key: Color::Rgb(181, 137, 0),
            border: Color::Rgb(186, 183, 175),
        }
    }

    fn dracula_palette() -> ColorPalette {
        ColorPalette {
            bg: Color::Rgb(40, 42, 54),
            fg: Color::Rgb(248, 248, 242),
            accent: Color::Rgb(189, 147, 249),
            accent2: Color::Rgb(80, 250, 123),
            title_bg: Color::Rgb(68, 71, 90),
            title_fg: Color::Rgb(189, 147, 249),
            status_bg: Color::Rgb(68, 71, 90),
            status_fg: Color::Rgb(189, 147, 249),
            line_num: Color::Rgb(98, 114, 164),
            search_highlight: Color::Rgb(255, 121, 198),
            selection: Color::Rgb(68, 71, 90),
            gutter_bg: Color::Rgb(35, 37, 48),
            modified: Color::Rgb(255, 85, 85),
            shortcut_key: Color::Rgb(241, 250, 140),
            border: Color::Rgb(98, 114, 164),
        }
    }

    fn nord_palette() -> ColorPalette {
        ColorPalette {
            bg: Color::Rgb(46, 52, 64),
            fg: Color::Rgb(216, 222, 233),
            accent: Color::Rgb(136, 192, 208),
            accent2: Color::Rgb(163, 190, 140),
            title_bg: Color::Rgb(59, 66, 82),
            title_fg: Color::Rgb(136, 192, 208),
            status_bg: Color::Rgb(59, 66, 82),
            status_fg: Color::Rgb(143, 188, 187),
            line_num: Color::Rgb(76, 86, 106),
            search_highlight: Color::Rgb(235, 203, 139),
            selection: Color::Rgb(67, 76, 94),
            gutter_bg: Color::Rgb(42, 48, 59),
            modified: Color::Rgb(191, 97, 106),
            shortcut_key: Color::Rgb(235, 203, 139),
            border: Color::Rgb(76, 86, 106),
        }
    }

    fn gruvbox_palette() -> ColorPalette {
        ColorPalette {
            bg: Color::Rgb(40, 40, 40),
            fg: Color::Rgb(235, 219, 178),
            accent: Color::Rgb(131, 165, 152),
            accent2: Color::Rgb(184, 187, 38),
            title_bg: Color::Rgb(50, 48, 47),
            title_fg: Color::Rgb(214, 153, 80),
            status_bg: Color::Rgb(50, 48, 47),
            status_fg: Color::Rgb(189, 174, 147),
            line_num: Color::Rgb(124, 111, 100),
            search_highlight: Color::Rgb(250, 189, 47),
            selection: Color::Rgb(60, 56, 54),
            gutter_bg: Color::Rgb(35, 35, 35),
            modified: Color::Rgb(251, 73, 52),
            shortcut_key: Color::Rgb(250, 189, 47),
            border: Color::Rgb(80, 73, 69),
        }
    }

    fn catppuccin_palette() -> ColorPalette {
        ColorPalette {
            bg: Color::Rgb(30, 30, 46),
            fg: Color::Rgb(205, 214, 244),
            accent: Color::Rgb(137, 180, 250),
            accent2: Color::Rgb(166, 227, 161),
            title_bg: Color::Rgb(49, 50, 68),
            title_fg: Color::Rgb(137, 180, 250),
            status_bg: Color::Rgb(49, 50, 68),
            status_fg: Color::Rgb(180, 190, 254),
            line_num: Color::Rgb(88, 91, 112),
            search_highlight: Color::Rgb(249, 226, 175),
            selection: Color::Rgb(69, 71, 90),
            gutter_bg: Color::Rgb(24, 24, 37),
            modified: Color::Rgb(243, 139, 168),
            shortcut_key: Color::Rgb(249, 226, 175),
            border: Color::Rgb(88, 91, 112),
        }
    }
}
