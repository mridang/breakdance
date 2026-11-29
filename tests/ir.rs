//! The `ir` command family, run through the built binary: `import`, `check`, `rules`, with real
//! database files in a temporary directory.

use std::fs;
use std::path::PathBuf;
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
    Command::new(env!("CARGO_BIN_EXE_super-ast"))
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
    let dir = std::env::temp_dir().join(format!("super-ast-ir-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn path_str(p: &PathBuf) -> String {
    p.to_string_lossy().into_owned()
}

/// The Go fixture with one public symbol taken out, written to the scratch directory.
fn go_without(dir: &PathBuf, qualified: &str) -> PathBuf {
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
fn import(language: &str, input: &PathBuf, db: &PathBuf) -> String {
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

#[test]
fn import_prints_the_snapshot_id_and_writes_the_database() {
    let dir = scratch("import");
    let db = dir.join("store.db");
    let o = run(&[
        "ir",
        "import",
        "go",
        &path_str(&fixture("go")),
        "--db",
        &path_str(&db),
    ]);
    assert_eq!(code(&o), 0, "{}", stderr(&o));
    assert_eq!(stdout(&o), "snapshot 1\n");
    assert!(db.exists());
}

#[test]
fn import_reads_a_raw_extractor_sample_through_the_adapter() {
    let dir = scratch("raw-sample");
    let db = dir.join("store.db");
    let sample = root().join("tests/fixtures/go/samples/leakdemo.json");
    assert_eq!(import("go", &sample, &db), "1");
}

#[test]
fn import_refuses_a_snapshot_written_for_another_language_with_exit_2() {
    let dir = scratch("import-mismatch");
    let db = dir.join("store.db");
    let o = run(&[
        "ir",
        "import",
        "python",
        &path_str(&fixture("go")),
        "--db",
        &path_str(&db),
    ]);
    assert_eq!(code(&o), 2);
    assert!(stderr(&o).contains("not python"), "{}", stderr(&o));
}

#[test]
fn a_second_import_into_the_same_file_gets_the_next_id() {
    let dir = scratch("second-import");
    let db = dir.join("store.db");
    assert_eq!(import("go", &fixture("go"), &db), "1");
    assert_eq!(import("python", &fixture("python"), &db), "2");
}

#[test]
fn identical_snapshots_check_clean_with_exit_0_and_no_output() {
    let dir = scratch("identical");
    let db = dir.join("store.db");
    import("go", &fixture("go"), &db);
    import("go", &fixture("go"), &db);
    let o = run(&[
        "ir",
        "check",
        &format!("{}#1", path_str(&db)),
        &format!("{}#2", path_str(&db)),
        "--language",
        "go",
    ]);
    assert_eq!(code(&o), 0, "{}", stderr(&o));
    assert_eq!(stdout(&o), "");
}

#[test]
fn a_removed_public_symbol_is_one_breaking_finding_and_exit_1() {
    let dir = scratch("removed");
    let db = dir.join("store.db");
    let removed = go_without(&dir, "example.com/lib.NewClient");
    import("go", &fixture("go"), &db);
    import("go", &removed, &db);
    let o = run(&[
        "ir",
        "check",
        &format!("{}#1", path_str(&db)),
        &format!("{}#2", path_str(&db)),
        "--language",
        "go",
    ]);
    assert_eq!(code(&o), 1, "{}", stderr(&o));
    let text = stdout(&o);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0].starts_with("breaking\tOBJECT_REMOVED\t"),
        "{}",
        lines[0]
    );
    assert!(lines[0].ends_with("public Function example.com/lib.NewClient was removed"));
}

#[test]
fn json_output_lists_each_finding_with_its_fields() {
    let dir = scratch("json");
    let db = dir.join("store.db");
    let removed = go_without(&dir, "example.com/lib.NewClient");
    import("go", &fixture("go"), &db);
    import("go", &removed, &db);
    let o = run(&[
        "ir",
        "check",
        &format!("{}#1", path_str(&db)),
        &format!("{}#2", path_str(&db)),
        "--language",
        "go",
        "--format",
        "json",
    ]);
    assert_eq!(code(&o), 1, "{}", stderr(&o));
    let items: serde_json::Value = serde_json::from_str(&stdout(&o)).unwrap();
    let items = items.as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["rule"], "OBJECT_REMOVED");
    assert_eq!(items[0]["severity"], "breaking");
    assert_eq!(items[0]["symbol"], "example.com/lib.NewClient");
    assert!(items[0]["message"].is_string());
}

#[test]
fn the_two_sides_of_a_check_may_live_in_different_files() {
    let dir = scratch("two-files");
    let old_db = dir.join("old.db");
    let new_db = dir.join("new.db");
    let removed = go_without(&dir, "example.com/lib.NewClient");
    import("go", &fixture("go"), &old_db);
    import("go", &removed, &new_db);
    let o = run(&[
        "ir",
        "check",
        &format!("{}#1", path_str(&old_db)),
        &format!("{}#1", path_str(&new_db)),
        "--language",
        "go",
    ]);
    assert_eq!(code(&o), 1, "{}", stderr(&o));
    assert_eq!(stdout(&o).lines().count(), 1);
}

#[test]
fn a_python_pair_checks_with_the_python_rules() {
    let dir = scratch("python");
    let db = dir.join("store.db");
    import("python", &fixture("python"), &db);
    import("python", &fixture("python"), &db);
    let o = run(&[
        "ir",
        "check",
        &format!("{}#1", path_str(&db)),
        &format!("{}#2", path_str(&db)),
        "--language",
        "python",
    ]);
    assert_eq!(code(&o), 0, "{}", stderr(&o));
}

#[test]
fn check_refuses_a_snapshot_of_another_language_with_exit_2() {
    let dir = scratch("mismatch");
    let db = dir.join("store.db");
    import("go", &fixture("go"), &db);
    import("go", &fixture("go"), &db);
    let o = run(&[
        "ir",
        "check",
        &format!("{}#1", path_str(&db)),
        &format!("{}#2", path_str(&db)),
        "--language",
        "python",
    ]);
    assert_eq!(code(&o), 2);
    assert!(stderr(&o).contains("not python"), "{}", stderr(&o));
}

#[test]
fn check_with_a_missing_snapshot_exits_2_and_names_it() {
    let dir = scratch("missing-snapshot");
    let db = dir.join("store.db");
    import("go", &fixture("go"), &db);
    let o = run(&[
        "ir",
        "check",
        &format!("{}#1", path_str(&db)),
        &format!("{}#99", path_str(&db)),
        "--language",
        "go",
    ]);
    assert_eq!(code(&o), 2);
    assert!(stderr(&o).contains("no snapshot 99"), "{}", stderr(&o));
}

#[test]
fn check_with_a_reference_that_is_not_db_and_snapshot_exits_2() {
    let o = run(&["ir", "check", "store.db", "store.db#1", "--language", "go"]);
    assert_eq!(code(&o), 2);
    assert!(
        stderr(&o).contains("is not <db>#<snapshot>"),
        "{}",
        stderr(&o)
    );
}

#[test]
fn check_with_a_database_that_does_not_exist_exits_2_and_creates_nothing() {
    let dir = scratch("no-file");
    let db = dir.join("absent.db");
    let o = run(&[
        "ir",
        "check",
        &format!("{}#1", path_str(&db)),
        &format!("{}#1", path_str(&db)),
        "--language",
        "go",
    ]);
    assert_eq!(code(&o), 2);
    assert!(!db.exists());
}

#[test]
fn check_without_language_or_with_an_unknown_format_exits_2() {
    let dir = scratch("usage");
    let db = dir.join("store.db");
    import("go", &fixture("go"), &db);
    let refs = [
        format!("{}#1", path_str(&db)),
        format!("{}#1", path_str(&db)),
    ];
    let no_language = run(&["ir", "check", &refs[0], &refs[1]]);
    assert_eq!(code(&no_language), 2);
    let bad_format = run(&[
        "ir",
        "check",
        &refs[0],
        &refs[1],
        "--language",
        "go",
        "--format",
        "xml",
    ]);
    assert_eq!(code(&bad_format), 2);
}

#[test]
fn import_without_a_db_or_with_an_unknown_language_exits_2() {
    let dir = scratch("import-usage");
    let no_db = run(&["ir", "import", "go", &path_str(&fixture("go"))]);
    assert_eq!(code(&no_db), 2);
    assert!(stderr(&no_db).contains("--db"), "{}", stderr(&no_db));
    let db = dir.join("store.db");
    let bad_language = run(&[
        "ir",
        "import",
        "cobol",
        &path_str(&fixture("go")),
        "--db",
        &path_str(&db),
    ]);
    assert_eq!(code(&bad_language), 2);
}

#[test]
fn rules_lists_object_removed_for_a_language_with_exit_0() {
    let o = run(&["ir", "rules", "--language", "python"]);
    assert_eq!(code(&o), 0, "{}", stderr(&o));
    let out = stdout(&o);
    assert!(
        out.starts_with("OBJECT_REMOVED\tbreaking\tpublic {kind} {symbol} was removed\n"),
        "{out}"
    );
    assert_eq!(out.lines().count(), 14, "{out}");
}

#[test]
fn rules_for_an_unknown_language_or_without_one_exits_2() {
    let unknown = run(&["ir", "rules", "--language", "cobol"]);
    assert_eq!(code(&unknown), 2);
    assert!(
        stderr(&unknown).contains("expected one of"),
        "{}",
        stderr(&unknown)
    );
    let missing = run(&["ir", "rules"]);
    assert_eq!(code(&missing), 2);
}

#[test]
fn an_unknown_ir_subcommand_prints_usage_and_exits_2() {
    let o = run(&["ir", "frobnicate"]);
    assert_eq!(code(&o), 2);
    assert!(stderr(&o).contains("usage:"), "{}", stderr(&o));
}
