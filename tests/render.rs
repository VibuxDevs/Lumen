use lumen::app::App;
use lumen::editor::Editor;
use lumen::renderer;
use ratatui::backend::TestBackend;
use ratatui::Terminal;

#[test]
fn render_empty_buffer_does_not_panic() {
    let app = App::new();
    let mut editor = Editor::new();
    let backend = TestBackend::new(80, 24);
    let mut terminal = Terminal::new(backend).unwrap();
    renderer::render(&mut terminal, &app, &mut editor).unwrap();
}

#[test]
fn render_nonempty_buffer_does_not_panic() {
    let mut app = App::new();
    app.set_text("hello world\nfoo bar baz\nline three here\n");
    let mut editor = Editor::new();
    editor.cursor_row = 1;
    editor.cursor_col = 3;
    let backend = TestBackend::new(80, 24);
    let mut terminal = Terminal::new(backend).unwrap();
    renderer::render(&mut terminal, &app, &mut editor).unwrap();
}

#[test]
fn render_with_search_panel_does_not_panic() {
    let mut app = App::new();
    app.set_text("alpha beta gamma\ndelta beta epsilon\n");
    app.search.open();
    app.search.query = "beta".to_string();
    let mut editor = Editor::new();
    let backend = TestBackend::new(100, 24);
    let mut terminal = Terminal::new(backend).unwrap();
    renderer::render(&mut terminal, &app, &mut editor).unwrap();
}

#[test]
fn render_with_explorer_does_not_panic() {
    let mut app = App::new();
    app.set_text("some content\n");
    app.explorer.open(std::path::Path::new("."), app.show_hidden_files);
    let mut editor = Editor::new();
    let backend = TestBackend::new(100, 24);
    let mut terminal = Terminal::new(backend).unwrap();
    renderer::render(&mut terminal, &app, &mut editor).unwrap();
}

#[test]
fn render_with_help_and_explorer_and_search_does_not_panic() {
    let mut app = App::new();
    app.set_text("line one\nline two\n");
    app.show_help = true;
    app.search.open_replace();
    app.search.query = "line".to_string();
    app.search.replacement = "row".to_string();
    app.explorer.open(std::path::Path::new("."), app.show_hidden_files);
    let mut editor = Editor::new();
    let backend = TestBackend::new(120, 30);
    let mut terminal = Terminal::new(backend).unwrap();
    renderer::render(&mut terminal, &app, &mut editor).unwrap();
}
