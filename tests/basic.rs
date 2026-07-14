use lumen::app::App;
use lumen::editor::Editor;

#[test]
fn app_can_load_and_save_text() {
    let mut app = App::new();
    let path = "./target/test-file.txt";
    std::fs::write(path, "hello\nworld\n").unwrap();

    app.load_file(path).unwrap();
    assert_eq!(app.text(), "hello\nworld\n");

    app.set_text("hello\nworld\n!");
    app.save_file().unwrap();

    let written = std::fs::read_to_string(path).unwrap();
    assert_eq!(written, "hello\nworld\n!");

    std::fs::remove_file(path).unwrap();
}

#[test]
fn app_can_undo_and_redo_text_changes() {
    let mut app = App::new();
    let mut editor = Editor::new();
    app.insert_char_at_cursor('H', &mut editor);
    app.insert_char_at_cursor('i', &mut editor);
    assert_eq!(app.text(), "Hi");

    app.undo();
    assert_eq!(app.text(), "H");

    app.redo();
    assert_eq!(app.text(), "Hi");
}

#[test]
fn app_can_insert_newlines_and_delete_characters() {
    let mut app = App::new();
    let mut editor = Editor::new();
    app.insert_char_at_cursor('a', &mut editor);
    app.insert_char_at_cursor('b', &mut editor);
    app.insert_newline_at_cursor(&mut editor);
    app.insert_char_at_cursor('c', &mut editor);
    assert_eq!(app.text(), "ab\nc");

    app.delete_char_at_cursor(&mut editor);
    assert_eq!(app.text(), "ab\n");
}
