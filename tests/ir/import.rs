use super::*;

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
    let sample = root().join("tests/fixtures/rust/samples/leakdemo.json");
    assert_eq!(import("rust", &sample, &db), "1");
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
