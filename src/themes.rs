use ratatui::style::Color;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Theme {
    Midnight,
    SolarizedDark,
    SolarizedLight,
    Dracula,
    Nord,
    Gruvbox,
    Catppuccin,
}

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

impl Theme {
    pub fn all() -> &'static [Self] {
        &[
            Self::Midnight,
            Self::SolarizedDark,
            Self::SolarizedLight,
            Self::Dracula,
            Self::Nord,
            Self::Gruvbox,
            Self::Catppuccin,
        ]
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Midnight => "midnight",
            Self::SolarizedDark => "solarized-dark",
            Self::SolarizedLight => "solarized-light",
            Self::Dracula => "dracula",
            Self::Nord => "nord",
            Self::Gruvbox => "gruvbox",
            Self::Catppuccin => "catppuccin",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "solarized-dark" => Self::SolarizedDark,
            "solarized-light" => Self::SolarizedLight,
            "dracula" => Self::Dracula,
            "nord" => Self::Nord,
            "gruvbox" => Self::Gruvbox,
            "catppuccin" => Self::Catppuccin,
            _ => Self::Midnight,
        }
    }

    pub fn palette(self) -> ColorPalette {
        match self {
            Self::Midnight => ColorPalette {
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
            },
            Self::SolarizedDark => ColorPalette {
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
            },
            Self::SolarizedLight => ColorPalette {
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
            },
            Self::Dracula => ColorPalette {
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
            },
            Self::Nord => ColorPalette {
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
            },
            Self::Gruvbox => ColorPalette {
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
            },
            Self::Catppuccin => ColorPalette {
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
            },
        }
    }

    pub fn parse_name(name: &str) -> Self {
        Self::from_str(name)
    }
}
