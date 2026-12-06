//! The `check` and `import` commands, run through the built binary.

mod errors;
mod explicit;
mod import;
mod output;
mod rules;

use std::path::PathBuf;
use std::process::{Command, Output};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn leakdemo(lang: &str) -> String {
    root()
        .join(format!(
            "tests/fixtures/{lang}/snapshots/leakdemo-{lang}.json"
        ))
        .to_string_lossy()
        .into_owned()
}

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_breakdance"))
        .args(args)
        .output()
        .unwrap()
}

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

fn scratch(name: &str, content: &str) -> String {
    let dir = std::env::temp_dir().join(format!("breakdance-check-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    std::fs::write(&path, content).unwrap();
    path.to_string_lossy().into_owned()
}

const LANGS: [&str; 10] = [
    "java",
    "dotnet",
    "php",
    "python",
    "ruby",
    "typescript",
    "go",
    "rust",
    "swift",
    "dart",
];

fn findings(o: &Output) -> Vec<serde_json::Value> {
    serde_json::from_str(&stdout(o)).unwrap()
}
