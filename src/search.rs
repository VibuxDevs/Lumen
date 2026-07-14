#[derive(Debug, Default)]
pub struct SearchState {
    pub query: String,
    pub replacement: String,
    pub visible: bool,
    pub replace_mode: bool,
    pub current_match: Option<(usize, usize)>,
    pub total_matches: usize,
}

impl SearchState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn open(&mut self) {
        self.visible = true;
        self.replace_mode = false;
    }

    pub fn open_replace(&mut self) {
        self.visible = true;
        self.replace_mode = true;
    }

    pub fn close(&mut self) {
        self.visible = false;
        self.query.clear();
        self.replacement.clear();
        self.current_match = None;
        self.total_matches = 0;
    }

    pub fn toggle(&mut self) {
        if self.visible {
            self.close();
        } else {
            self.open();
        }
    }

    pub fn toggle_replace(&mut self) {
        self.replace_mode = !self.replace_mode;
    }
}
