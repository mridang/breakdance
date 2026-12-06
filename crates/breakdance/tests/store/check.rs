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
    let imported_json = run(&[
        "import",
        "rust",
        &path("tests/fixtures/rust/samples/leakdemo-html"),
    ]);
    let file_path = std::env::temp_dir().join(format!(
        "breakdance-store-{}-check.json",
        std::process::id()
    ));
    std::fs::write(&file_path, &imported_json.stdout).unwrap();
    let file = run(&["check", file_path.to_str().unwrap(), "--format", "json"]);
    let strip = |o: &Output| {
        let mut v: Vec<serde_json::Value> = serde_json::from_str(&stdout(o)).unwrap();
        v.iter_mut().for_each(|f| {
            f.as_object_mut().unwrap().remove("snapshot");
        });
        v
    };
    assert_eq!(stored.status.code(), Some(0));
    assert_eq!(stored.status.code(), file.status.code());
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
