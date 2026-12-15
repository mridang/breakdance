//! The `ir` command family, run through the built binary: `import`, `check`, `rules`, with real
//! database files in a temporary directory.

mod check;
mod check_errors;
mod check_repo_files;
mod check_usage;
mod import;
mod rules;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn fixture(lang: &str) -> PathBuf {
    root()
        .join("tests")
        .join("fixtures")
        .join(lang)
        .join("snapshots")
        .join(format!("leakdemo-{lang}.json"))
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

fn code(o: &Output) -> i32 {
    o.status.code().unwrap()
}

/// A fresh, empty directory for one test.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("breakdance-ir-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn path_str(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

/// The Go fixture with one public symbol taken out, written to the scratch directory.
fn go_without(dir: &Path, qualified: &str) -> PathBuf {
    let text = fs::read_to_string(fixture("go")).unwrap();
    let mut value: serde_json::Value = serde_json::from_str(&text).unwrap();
    let symbols = value["symbols"].as_array_mut().unwrap();
    let before = symbols.len();
    symbols.retain(|s| s["id"] != qualified);
    assert_eq!(symbols.len() + 1, before, "{qualified} not in the fixture");
    let out = dir.join("go-removed.json");
    fs::write(&out, serde_json::to_string(&value).unwrap()).unwrap();
    out
}

/// Imports one input into a database and returns the printed snapshot id.
fn import(language: &str, input: &Path, db: &Path) -> String {
    let o = run(&[
        "ir",
        "import",
        language,
        &path_str(input),
        "--db",
        &path_str(db),
    ]);
    assert_eq!(code(&o), 0, "{}", stderr(&o));
    stdout(&o)
        .trim()
        .trim_start_matches("snapshot ")
        .to_string()
}
