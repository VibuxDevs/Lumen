use std::{env, error::Error, io, time::Duration};

use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};

use lumen::{app::App, config::Config, editor::Editor, renderer};

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    let mut app = App::new();
    let mut editor = Editor::new();

    if let Some(path) = args.get(1) {
        let p = std::path::Path::new(path);
        if p.exists() {
            app.load_file(path)?;
            if let Some(parent) = p.parent() {
                app.explorer.set_root(parent);
            }
        } else {
            app.file_path = Some(path.clone());
            app.status_message = format!("New file {}", path);
        }
    }

    if let Ok(home_dir) = env::var("HOME") {
        let config_path = std::path::Path::new(&home_dir).join(".config/lumen/config.toml");
        if config_path.exists() {
            if let Ok(contents) = std::fs::read_to_string(&config_path) {
                if let Ok(config) = Config::load_from_str(&contents) {
                    app.apply_config(config);
                }
            }
        }
    }

    editor.reset();

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut running = true;
    let mut confirm_quit = false;
    while running {
        renderer::render(&mut terminal, &app, &mut editor)?;

        if event::poll(Duration::from_millis(50))? {
            match event::read()? {
                Event::Key(key) if key.kind == KeyEventKind::Press => {
                    if app.search.visible {
                        handle_search_input(key, &mut app, &mut editor);
                    } else if app.explorer.visible {
                        handle_explorer_input(key, &mut app, &mut editor);
                    } else {
                        handle_normal_input(key, &mut app, &mut editor, &mut running, &mut confirm_quit);
                        if !(key.code == KeyCode::Char('q')
                            && key.modifiers.contains(KeyModifiers::CONTROL))
                        {
                            confirm_quit = false;
                        }
                    }
                }
                _ => {}
            }
        }
    }

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    Ok(())
}

fn handle_normal_input(
    key: crossterm::event::KeyEvent,
    app: &mut App,
    editor: &mut Editor,
    running: &mut bool,
    confirm_quit: &mut bool,
) {
    match key.code {
        KeyCode::Char('q') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            if app.modified && !*confirm_quit {
                app.status_message = "Unsaved changes! Press Ctrl+Q again to quit".to_string();
                *confirm_quit = true;
            } else {
                *running = false;
            }
        }
        KeyCode::Char('s') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            if let Err(err) = app.save_file() {
                app.status_message = err.to_string();
            }
        }
        KeyCode::Char('g') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            app.show_help = !app.show_help;
        }
        KeyCode::Char('f') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            app.search.open();
            app.status_message = "Search mode".to_string();
        }
        KeyCode::Char('h') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            app.search.open_replace();
            app.status_message = "Replace mode".to_string();
        }
        KeyCode::Char('e') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            if app.explorer.visible {
                app.explorer.visible = false;
            } else {
                let start_dir = app.file_path.as_ref()
                    .and_then(|p| std::path::Path::new(p).parent())
                    .unwrap_or(std::path::Path::new("."));
                app.explorer.open(start_dir);
            }
        }
        KeyCode::Char('z') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            app.undo();
            editor.clamp(app);
        }
        KeyCode::Char('y') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            app.redo();
            editor.clamp(app);
        }
        KeyCode::Backspace => {
            app.delete_char_at_cursor(editor);
        }
        KeyCode::Enter => {
            app.insert_newline_at_cursor(editor);
        }
        KeyCode::Up => {
            editor.move_up(app);
        }
        KeyCode::Down => {
            editor.move_down(app);
        }
        KeyCode::Left => {
            editor.move_left(app);
        }
        KeyCode::Right => {
            editor.move_right(app);
        }
        KeyCode::Home => {
            editor.move_home();
        }
        KeyCode::End => {
            editor.move_end(app);
        }
        KeyCode::PageUp => {
            editor.move_page_up(app);
        }
        KeyCode::PageDown => {
            editor.move_page_down(app);
        }
        KeyCode::F(1) => {
            app.show_help = !app.show_help;
        }
        KeyCode::Char(c) => {
            app.insert_char_at_cursor(c, editor);
        }
        _ => {}
    }
}

fn handle_search_input(key: crossterm::event::KeyEvent, app: &mut App, editor: &mut Editor) {
    match key.code {
        KeyCode::Esc => {
            app.search.close();
            app.status_message = "Search closed".to_string();
        }
        KeyCode::Enter => {
            if !app.search.query.is_empty() {
                if let Some((row, col)) = app.search_forward(&app.search.query, editor.cursor_row, editor.cursor_col) {
                    editor.cursor_row = row;
                    editor.cursor_col = col;
                    app.search.current_match = Some((row, col));
                    app.search.total_matches += 1;
                    app.status_message = format!("Found match at {}:{}", row + 1, col + 1);
                } else if let Some((row, col)) = app.search_forward(&app.search.query, 0, 0) {
                    editor.cursor_row = row;
                    editor.cursor_col = col;
                    app.search.current_match = Some((row, col));
                    app.status_message = format!("Wrapped to {}:{}", row + 1, col + 1);
                } else {
                    app.status_message = "No matches found".to_string();
                }
            }
        }
        KeyCode::Char('r') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            app.search.toggle_replace();
        }
        KeyCode::Backspace => {
            app.search.query.pop();
            app.search.total_matches = app.highlight_matches(&app.search.query).len();
        }
        KeyCode::Char(c) => {
            app.search.query.push(c);
            app.search.total_matches = app.highlight_matches(&app.search.query).len();
        }
        _ => {}
    }
}

fn handle_explorer_input(key: crossterm::event::KeyEvent, app: &mut App, editor: &mut Editor) {
    match key.code {
        KeyCode::Esc | KeyCode::Char('e') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            app.explorer.visible = false;
        }
        KeyCode::Up | KeyCode::Char('k') => {
            app.explorer.move_up();
        }
        KeyCode::Down | KeyCode::Char('j') => {
            app.explorer.move_down();
        }
        KeyCode::Enter => {
            if let Some(path) = app.explorer.enter() {
                let path_str = path.display().to_string();
                if let Err(err) = app.load_file(&path_str) {
                    app.status_message = err.to_string();
                } else {
                    editor.reset();
                    app.explorer.visible = false;
                }
            }
        }
        KeyCode::Backspace => {
            app.explorer.go_up();
        }
        _ => {}
    }
}
