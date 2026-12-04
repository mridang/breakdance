use super::*;

#[test]
fn check_from_the_store_gives_the_same_findings_as_file_mode() {
    let db = imported("check.db");
    let stored = run(&[
        "check",
        "--db",
        &db,
        "--revision",
        "latest",
        "--format",
        "json",
    ]);
    let file = run(&[
        "check",
        &path("tests/fixtures/rust/snapshots/leakdemo-rust.json"),
        "--format",
        "json",
    ]);
    let strip = |o: &Output| {
        let mut v: Vec<serde_json::Value> = serde_json::from_str(&stdout(o)).unwrap();
        v.iter_mut().for_each(|f| {
            f.as_object_mut().unwrap().remove("snapshot");
        });
        v
    };
    assert_eq!(stored.status.code(), Some(1));
    assert_eq!(stored.status.code(), file.status.code());
    assert!(!strip(&stored).is_empty());
    assert_eq!(strip(&stored), strip(&file));
}

#[test]
fn check_revision_needs_a_known_revision_and_a_db() {
    let db = imported("rev.db");
    assert_eq!(
        run(&["check", "--db", &db, "--revision", "7"])
            .status
            .code(),
        Some(2)
    );
    assert_eq!(run(&["check", "--revision", "1"]).status.code(), Some(2));
}
