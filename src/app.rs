use crate::{buffer::Buffer, config::Config, editor::Editor, explorer::Explorer, search::SearchState, themes::Theme};

fn byte_offset_to_row_col(text: &str, byte_offset: usize) -> (usize, usize) {
    let mut row = 0;
    let mut col = 0;
    let mut current_offset = 0;
    for ch in text.chars() {
        if current_offset >= byte_offset {
            break;
        }
        if ch == '\n' {
            row += 1;
            col = 0;
        } else {
            col += 1;
        }
        current_offset += ch.len_utf8();
    }
    (row, col)
}

#[derive(Debug)]
pub struct App {
    pub file_path: Option<String>,
    pub status_message: String,
    pub modified: bool,
    pub theme: Theme,
    pub themes: Vec<Theme>,
    pub line_numbers: bool,
    pub relative_numbers: bool,
    pub mouse: bool,
    pub autosave: bool,
    pub show_help: bool,
    pub explorer_width: u16,
    pub header_height: u16,
    pub footer_height: u16,
    pub search_panel_width: u16,
    pub page_size: u16,
    pub show_hidden_files: bool,
    pub search: SearchState,
    pub explorer: Explorer,
    history: Vec<String>,
    future: Vec<String>,
    buffer: Buffer,
}

impl Default for App {
    fn default() -> Self {
        let midnight = Theme::parse_name("midnight");
        let themes = Theme::all_names()
            .into_iter()
            .map(|name| Theme::parse_name(name))
            .collect();
        Self {
            file_path: None,
            status_message: String::from("Press Ctrl+S to save, Ctrl+Q to quit"),
            modified: false,
            theme: midnight,
            themes,
            line_numbers: true,
            relative_numbers: false,
            mouse: false,
            autosave: false,
            show_help: false,
            explorer_width: 24,
            header_height: 4,
            footer_height: 3,
            search_panel_width: 36,
            page_size: 20,
            show_hidden_files: false,
            search: SearchState::new(),
            explorer: Explorer::new(),
            history: Vec::new(),
            future: Vec::new(),
            buffer: Buffer::new(),
        }
    }
}

impl App {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn load_file(&mut self, path: &str) -> std::io::Result<()> {
        let content = std::fs::read_to_string(path)?;
        self.file_path = Some(path.to_string());
        self.buffer = Buffer::from_str(&content);
        self.modified = false;
        self.history.clear();
        self.future.clear();
        self.status_message = format!("Loaded {}", path);
        Ok(())
    }

    pub fn save_file(&mut self) -> std::io::Result<()> {
        let content = self.buffer.text.clone();
        if let Some(path) = &self.file_path {
            std::fs::write(path, &content)?;
            self.modified = false;
            self.status_message = format!("Saved {}", path);
            return Ok(());
        }

        let new_path = "untitled.txt";
        std::fs::write(new_path, &content)?;
        self.file_path = Some(new_path.to_string());
        self.modified = false;
        self.status_message = format!("Saved {}", new_path);
        Ok(())
    }

    pub fn text(&self) -> &str {
        &self.buffer.text
    }

    pub fn line(&self, index: usize) -> Option<&str> {
        self.buffer.text.lines().nth(index)
    }

    pub fn line_count(&self) -> usize {
        self.buffer.text.lines().count()
    }

    pub fn set_text(&mut self, text: &str) {
        self.buffer = Buffer::from_str(text);
        self.modified = true;
    }

    pub fn apply_config(&mut self, config: Config) {
        if let Some(theme_name) = config.theme {
            if let Some(found) = Theme::find(&self.themes, &theme_name) {
                self.theme = found.clone();
            }
        }
        if let Some(numbers) = config.line_numbers {
            self.line_numbers = numbers;
        }
        if let Some(relative) = config.relative_numbers {
            self.relative_numbers = relative;
        }
        if let Some(mouse) = config.mouse {
            self.mouse = mouse;
        }
        if let Some(autosave) = config.autosave {
            self.autosave = autosave;
        }
        if let Some(width) = config.explorer_width {
            self.explorer_width = width;
        }
        if let Some(height) = config.header_height {
            self.header_height = height;
        }
        if let Some(height) = config.footer_height {
            self.footer_height = height;
        }
        if let Some(width) = config.search_panel_width {
            self.search_panel_width = width;
        }
        if let Some(size) = config.page_size {
            self.page_size = size;
        }
        if let Some(hidden) = config.show_hidden_files {
            self.show_hidden_files = hidden;
        }
        self.status_message = format!(
            "Config loaded: theme={}, line_numbers={}, autosave={}",
            self.theme.name,
            self.line_numbers,
            self.autosave
        );
    }

    fn autosave_if_enabled(&mut self) {
        if self.autosave {
            if let Some(path) = &self.file_path {
                if let Err(err) = std::fs::write(path, &self.buffer.text) {
                    self.status_message = err.to_string();
                } else {
                    self.status_message = format!("Auto-saved {}", path);
                }
            }
        }
    }

    fn record_history(&mut self) {
        self.history.push(self.buffer.text.clone());
        self.future.clear();
    }

    pub fn insert_char_at_cursor(&mut self, ch: char, editor: &mut Editor) {
        self.record_history();
        self.buffer.insert_char_at(ch, editor.cursor_row, editor.cursor_col);
        self.modified = true;
        self.status_message = format!("Inserted {}", ch);
        self.autosave_if_enabled();

        if ch == '\n' {
            editor.cursor_row = editor.cursor_row.saturating_add(1);
            editor.cursor_col = 0;
        } else {
            editor.cursor_col = editor.cursor_col.saturating_add(1);
        }
    }

    pub fn insert_newline_at_cursor(&mut self, editor: &mut Editor) {
        self.insert_char_at_cursor('\n', editor);
    }

    pub fn delete_char_at_cursor(&mut self, editor: &mut Editor) {
        if self.buffer.text.is_empty() {
            self.status_message = "Buffer is empty".to_string();
            return;
        }

        let removed = self.buffer.delete_char_at(editor.cursor_row, editor.cursor_col);
        if removed.is_none() {
            self.status_message = "At start of buffer".to_string();
            return;
        }

        self.modified = true;
        self.status_message = "Deleted character".to_string();
        self.autosave_if_enabled();

        if removed == Some('\n') {
            let previous_line = self
                .buffer
                .text
                .split('\n')
                .nth(editor.cursor_row.saturating_sub(1))
                .unwrap_or("")
                .chars()
                .count();
            editor.cursor_row = editor.cursor_row.saturating_sub(1);
            editor.cursor_col = previous_line;
        } else if editor.cursor_col > 0 {
            editor.cursor_col = editor.cursor_col.saturating_sub(1);
        }
    }

    pub fn undo(&mut self) {
        if let Some(previous) = self.history.pop() {
            self.future.push(self.buffer.text.clone());
            self.buffer = Buffer::from_str(&previous);
            self.modified = true;
            self.status_message = "Undid change".to_string();
        }
    }

    pub fn redo(&mut self) {
        if let Some(next) = self.future.pop() {
            self.history.push(self.buffer.text.clone());
            self.buffer = Buffer::from_str(&next);
            self.modified = true;
            self.status_message = "Redid change".to_string();
        }
    }

    pub fn search_forward(&self, query: &str, from_row: usize, from_col: usize) -> Option<(usize, usize)> {
        if query.is_empty() {
            return None;
        }
        let text = &self.buffer.text;
        let lines: Vec<&str> = text.lines().collect();

        let mut char_offset = 0;
        for row in 0..from_row {
            char_offset += lines[row].len() + 1;
        }
        char_offset += from_col;

        let text_bytes = text.as_bytes();
        let query_bytes = query.as_bytes();

        if char_offset >= text_bytes.len() {
            return None;
        }

        if let Some(pos) = text_bytes[char_offset..].windows(query_bytes.len())
            .position(|w| w == query_bytes)
        {
            let absolute = char_offset + pos;
            let (row, col) = byte_offset_to_row_col(&text, absolute);
            return Some((row, col));
        }

        if let Some(pos) = text_bytes.windows(query_bytes.len())
            .position(|w| w == query_bytes)
        {
            let (row, col) = byte_offset_to_row_col(&text, pos);
            return Some((row, col));
        }

        None
    }

    pub fn replace_at_cursor(&mut self, query: &str, replacement: &str, editor: &mut Editor) -> bool {
        let line = match self.line(editor.cursor_row) {
            Some(l) => l.to_string(),
            None => return false,
        };
        let col = editor.cursor_col;
        if col + query.len() <= line.len() && &line[col..col + query.len()] == query {
            self.record_history();
            let new_line = format!("{}{}{}", &line[..col], replacement, &line[col + query.len()..]);
            let lines: Vec<String> = self.buffer.text.lines().map(String::from).collect();
            let mut new_lines: Vec<String> = lines;
            if editor.cursor_row < new_lines.len() {
                new_lines[editor.cursor_row] = new_line;
            }
            self.buffer.text = new_lines.join("\n");
            self.modified = true;
            editor.cursor_col += replacement.len();
            self.autosave_if_enabled();
            true
        } else {
            false
        }
    }

    pub fn replace_all(&mut self, query: &str, replacement: &str) -> usize {
        if query.is_empty() {
            return 0;
        }
        let count = self.buffer.text.matches(query).count();
        if count == 0 {
            return 0;
        }
        self.record_history();
        self.buffer.text = self.buffer.text.replace(query, replacement);
        self.modified = true;
        self.status_message = format!("Replaced {} occurrences", count);
        self.autosave_if_enabled();
        count
    }

    pub fn explorer_visible(&self) -> bool {
        self.explorer.visible
    }

    pub fn explorer_entries(&self) -> Vec<(&str, bool)> {
        self.explorer.entries.iter().map(|e| (e.name.as_str(), e.is_dir)).collect()
    }

    pub fn explorer_selected(&self) -> usize {
        self.explorer.selected
    }

    pub fn explorer_root_name(&self) -> String {
        self.explorer.root
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| self.explorer.root.display().to_string())
    }

    pub fn highlight_matches(&self, query: &str) -> Vec<(usize, usize, usize)> {
        if query.is_empty() {
            return Vec::new();
        }
        let mut matches = Vec::new();
        for (row, line) in self.buffer.text.lines().enumerate() {
            let mut start = 0;
            while let Some(pos) = line[start..].find(query) {
                matches.push((row, start + pos, query.len()));
                start += pos + 1;
            }
        }
        matches
    }
}
