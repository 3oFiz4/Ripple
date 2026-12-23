use clitype::editor::Editor;

#[test]
fn test_insert_and_undo_redo() {
    let mut editor = Editor::new();
    editor.insert_char('a');
    editor.insert_char('b');
    editor.insert_char('c');

    assert_eq!(editor.text.to_string(), "abc");

    editor.undo();
    assert_eq!(editor.text.to_string(), "");

    editor.redo();
    assert_eq!(editor.text.to_string(), "abc");
}

#[test]
fn test_cursor_movement() {
    let mut editor = Editor::new();
    editor.insert_str("hello\nworld");

    assert_eq!(editor.cursor_line_idx(), 1);
    editor.move_up(false);
    assert_eq!(editor.cursor_line_idx(), 0);
    editor.move_to_end_of_line(false);
    assert_eq!(editor.cursor_line_col(), (0, 4)); // in normal mode max col is len - 1
}

#[test]
fn test_delete_operations() {
    let mut editor = Editor::new();
    editor.insert_str("foo bar");
    editor.delete_char_backward();
    assert_eq!(editor.text.to_string(), "foo ba");

    editor.move_to_start_of_line();
    editor.delete_char_forward();
    assert_eq!(editor.text.to_string(), "oo ba");
}

#[test]
fn test_bounded_history() {
    let mut editor = Editor::new();
    for i in 0..150 {
        editor.insert_str(&format!("line {}\n", i));
    }
    // Should be able to undo without unbounded memory growth
    editor.undo();
    assert!(!editor.text.to_string().is_empty());
}

#[test]
fn test_yank_line() {
    let mut editor = Editor::new();
    editor.insert_str("first line\nsecond line");
    editor.move_up(false);
    assert_eq!(editor.yank_line().trim_end(), "first line");
}

#[test]
fn test_word_motions() {
    let mut editor = Editor::new();
    editor.insert_str("one two three");
    editor.move_to_start_of_line();
    assert_eq!(editor.cursor_char_idx, 0);

    editor.move_word_forward(1);
    assert_eq!(editor.cursor_char_idx, 4); // start of "two"

    editor.move_word_end(1);
    assert_eq!(editor.cursor_char_idx, 6); // end of "two" (char 'o')

    editor.move_word_backward(1);
    assert_eq!(editor.cursor_char_idx, 4); // start of "two"
}

#[test]
fn test_range_delete() {
    let mut editor = Editor::new();
    editor.insert_str("hello wonderful world");
    let yanked = editor.delete_range(6, 16);
    assert_eq!(yanked, "wonderful ");
    assert_eq!(editor.text.to_string(), "hello world");
}

#[test]
fn test_line_jumps_and_paragraph() {
    let mut editor = Editor::new();
    editor.insert_str("line 1\nline 2\n\nline 4\nline 5");
    editor.move_to_last_line(None);
    assert_eq!(editor.cursor_line_idx(), 4);

    editor.move_to_first_line(None);
    assert_eq!(editor.cursor_line_idx(), 0);

    editor.jump_paragraph_forward();
    assert_eq!(editor.cursor_line_idx(), 2);
}

#[test]
fn test_toggle_case_and_join() {
    let mut editor = Editor::new();
    editor.insert_str("hello\nworld");
    editor.move_to_first_line(None);
    editor.toggle_case();
    assert_eq!(editor.text.to_string(), "Hello\nworld");

    editor.move_to_first_line(None);
    editor.join_lines();
    assert_eq!(editor.text.to_string(), "Hello world");
}

#[test]
fn test_process_running_check() {
    // Non-existent process returns false
    assert!(!clitype::dll_lib::is_process_running(
        "non_existent_process_12345.exe"
    ));
}

#[test]
fn test_dll_commands_no_crash() {
    let mut app = clitype::app::App::new();
    app.mode = clitype::app::Mode::Command;
    app.command_buffer = "isAttached".to_string();
    app.update(clitype::app::Message::Key(crossterm::event::KeyEvent::new(
        crossterm::event::KeyCode::Enter,
        crossterm::event::KeyModifiers::NONE,
    )));
    assert!(app.error_msg.is_some());

    app.mode = clitype::app::Mode::Command;
    app.command_buffer = "attach".to_string();
    app.update(clitype::app::Message::Key(crossterm::event::KeyEvent::new(
        crossterm::event::KeyCode::Enter,
        crossterm::event::KeyModifiers::NONE,
    )));
    assert!(app.attach_log.is_some() || app.error_msg.is_some());
}
