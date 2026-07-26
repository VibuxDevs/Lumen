use std::path::{Path, PathBuf};

#[derive(Debug)]
pub struct FileEntry {
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
}

#[derive(Debug)]
pub struct Explorer {
    pub visible: bool,
    pub entries: Vec<FileEntry>,
    pub selected: usize,
    pub root: PathBuf,
}

impl Default for Explorer {
    fn default() -> Self {
        Self {
            visible: false,
            entries: Vec::new(),
            selected: 0,
            root: PathBuf::from("."),
        }
    }
}

impl Explorer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn toggle(&mut self) {
        self.visible = !self.visible;
    }

    pub fn set_root(&mut self, dir: &Path) {
        self.root = dir.to_path_buf();
        self.selected = 0;
    }

    pub fn open(&mut self, dir: &Path, show_hidden_files: bool) {
        self.root = dir.to_path_buf();
        self.refresh(show_hidden_files);
        self.visible = true;
    }

    pub fn refresh(&mut self, show_hidden_files: bool) {
        self.entries.clear();
        if let Ok(read_dir) = std::fs::read_dir(&self.root) {
            let mut items: Vec<FileEntry> = read_dir
                .filter_map(|e| e.ok())
                .filter_map(|e| {
                    let path = e.path();
                    let name = path.file_name()?.to_string_lossy().to_string();
                    if !show_hidden_files && name.starts_with('.') {
                        return None;
                    }
                    let is_dir = path.is_dir();
                    Some(FileEntry {
                        name,
                        path,
                        is_dir,
                    })
                })
                .collect();

            items.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then_with(|| a.name.cmp(&b.name)));
            self.entries = items;
        }
        self.selected = 0;
    }

    pub fn move_up(&mut self) {
        if self.selected > 0 {
            self.selected -= 1;
        }
    }

    pub fn move_down(&mut self) {
        if self.selected + 1 < self.entries.len() {
            self.selected += 1;
        }
    }

    pub fn enter(&mut self, show_hidden_files: bool) -> Option<PathBuf> {
        if let Some(entry) = self.entries.get(self.selected) {
            if entry.is_dir {
                let dir_path = entry.path.clone();
                self.root = dir_path;
                self.refresh(show_hidden_files);
                None
            } else {
                Some(entry.path.clone())
            }
        } else {
            None
        }
    }

    pub fn go_up(&mut self, show_hidden_files: bool) {
        if let Some(parent) = self.root.parent() {
            self.root = parent.to_path_buf();
            self.refresh(show_hidden_files);
        }
    }

    pub fn selected_path(&self) -> Option<&Path> {
        self.entries.get(self.selected).map(|e| e.path.as_path())
    }
}
