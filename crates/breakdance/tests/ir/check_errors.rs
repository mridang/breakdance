use super::*;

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
