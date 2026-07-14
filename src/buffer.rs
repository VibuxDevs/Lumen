#[derive(Debug, Default)]
pub struct Buffer {
    pub text: String,
    pub cursor: usize,
}

impl Buffer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_str(text: &str) -> Self {
        Self {
            text: text.to_string(),
            cursor: 0,
        }
    }

    fn offset_at(&self, row: usize, col: usize) -> usize {
        let mut offset = 0;
        let mut current_row = 0;

        for line in self.text.split('\n') {
            if current_row == row {
                return offset + col.min(line.chars().count());
            }
            offset += line.chars().count() + 1;
            current_row += 1;
        }

        self.text.chars().count()
    }

    pub fn insert_char_at(&mut self, ch: char, row: usize, col: usize) {
        let offset = self.offset_at(row, col);
        let mut chars: Vec<char> = self.text.chars().collect();
        chars.insert(offset, ch);
        self.text = chars.into_iter().collect();
        self.cursor = offset.saturating_add(1);
    }

    pub fn delete_char_at(&mut self, row: usize, col: usize) -> Option<char> {
        let offset = self.offset_at(row, col);
        if offset == 0 {
            return None;
        }

        let mut chars: Vec<char> = self.text.chars().collect();
        let removed = chars.remove(offset.saturating_sub(1));
        self.text = chars.into_iter().collect();
        self.cursor = offset.saturating_sub(1);
        Some(removed)
    }
}
