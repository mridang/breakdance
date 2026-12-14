use super::*;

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
        lines[0].starts_with("breaking\tOBJECT_DECLARATION_REMOVED\t"),
        "{}",
        lines[0]
    );
    assert!(lines[0].ends_with("The function NewClient was removed. Code that uses it fails."));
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
    assert_eq!(items[0]["rule"], "OBJECT_DECLARATION_REMOVED");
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
