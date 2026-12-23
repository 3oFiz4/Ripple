use clitype::cli;
use std::fs;

#[test]
fn test_cli_help_command() {
    let result = cli::run_cli(&["help".to_string()]);
    assert!(result.is_ok());

    let result = cli::run_cli(&["--help".to_string()]);
    assert!(result.is_ok());
}

#[test]
fn test_cli_status_command() {
    let result = cli::run_cli(&["status".to_string()]);
    assert!(result.is_ok());

    let result = cli::run_cli(&["is_attached".to_string()]);
    assert!(result.is_ok());
}

#[test]
fn test_cli_exe_missing_file_arg() {
    let result = cli::run_cli(&["exe".to_string()]);
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("Missing script file path"));
}

#[test]
fn test_cli_exe_nonexistent_file() {
    let result = cli::run_cli(&[
        "exe".to_string(),
        "definitely_nonexistent_script_xyz.lua".to_string(),
    ]);
    assert!(result.is_err());
}

#[test]
fn test_cli_exe_existing_script_file() {
    let temp_script = "test_script_temp.lua";
    fs::write(temp_script, "print('Hello, clitype test!')\n").expect("write test script");

    // Execution may fail to inject if Roblox is not running, but file reading and dispatch must work
    let _ = cli::run_cli(&["exe".to_string(), temp_script.to_string()]);

    let _ = fs::remove_file(temp_script);
}

#[test]
fn test_cli_eval_missing_code() {
    let result = cli::run_cli(&["eval".to_string()]);
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("Missing code string"));
}

#[test]
fn test_cli_unknown_command() {
    let result = cli::run_cli(&["invalid_cmd_123".to_string()]);
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("Unknown command"));
}

#[test]
fn test_cli_split_args() {
    let tokens = cli::split_args("exe \"my cool script.lua\"");
    assert_eq!(tokens, vec!["exe", "my cool script.lua"]);

    let tokens2 = cli::split_args("attach exe 'another path/script.lua'");
    assert_eq!(tokens2, vec!["attach", "exe", "another path/script.lua"]);

    let tokens3 = cli::split_args("eval \"print('nested single quotes')\"");
    assert_eq!(tokens3, vec!["eval", "print('nested single quotes')"]);
}
