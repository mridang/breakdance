use super::*;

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
