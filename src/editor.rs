use crate::app::App;

#[derive(Debug, Default)]
pub struct Editor {
    pub cursor_row: usize,
    pub cursor_col: usize,
    pub scroll: usize,
}

impl Editor {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn move_up(&mut self, app: &App) {
        if self.cursor_row > 0 {
            self.cursor_row -= 1;
            self.clamp_col(app);
        }
    }

    pub fn move_down(&mut self, app: &App) {
        if self.cursor_row + 1 < app.line_count().max(1) {
            self.cursor_row += 1;
            self.clamp_col(app);
        }
    }

    pub fn move_left(&mut self, app: &App) {
        if self.cursor_col > 0 {
            self.cursor_col -= 1;
        } else if self.cursor_row > 0 {
            self.cursor_row -= 1;
            self.cursor_col = app
                .line(self.cursor_row)
                .map(|l| l.chars().count())
                .unwrap_or(0);
        }
    }

    pub fn move_right(&mut self, app: &App) {
        let line_len = app
            .line(self.cursor_row)
            .map(|l| l.chars().count())
            .unwrap_or(0);
        if self.cursor_col < line_len {
            self.cursor_col += 1;
        } else if self.cursor_row + 1 < app.line_count().max(1) {
            self.cursor_row += 1;
            self.cursor_col = 0;
        }
    }

    pub fn move_home(&mut self) {
        self.cursor_col = 0;
    }

    pub fn move_end(&mut self, app: &App) {
        if let Some(line) = app.line(self.cursor_row) {
            self.cursor_col = line.chars().count();
        }
    }

    pub fn move_page_up(&mut self, app: &App) {
        for _ in 0..app.page_size {
            if self.cursor_row == 0 {
                break;
            }
            self.move_up(app);
        }
    }

    pub fn move_page_down(&mut self, app: &App) {
        for _ in 0..app.page_size {
            if self.cursor_row + 1 >= app.line_count().max(1) {
                break;
            }
            self.move_down(app);
        }
    }

    fn clamp_col(&mut self, app: &App) {
        if let Some(line) = app.line(self.cursor_row) {
            let line_len = line.chars().count();
            if self.cursor_col > line_len {
                self.cursor_col = line_len;
            }
        }
    }

    pub fn clamp(&mut self, app: &App) {
        let line_count = app.line_count().max(1);
        if self.cursor_row >= line_count {
            self.cursor_row = line_count - 1;
        }
        self.clamp_col(app);
    }

    pub fn reset(&mut self) {
        self.cursor_row = 0;
        self.cursor_col = 0;
    }
}
