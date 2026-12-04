use super::*;

fn sample(rel: &str) -> String {
    let (lang, file) = rel.split_once('/').unwrap();
    root()
        .join("tests")
        .join("fixtures")
        .join(lang)
        .join("samples")
        .join(file)
        .to_string_lossy()
        .into_owned()
}

#[test]
fn import_writes_a_snapshot_that_check_can_read() {
    let out = scratch("imported.json", "");
    let o = run(&["import", "rust", &sample("rust/leakdemo.json"), "-o", &out]);
    assert_eq!(o.status.code(), Some(0), "{}", stderr(&o));
    let o = run(&["check", &out, "--format", "json"]);
    assert_eq!(o.status.code(), Some(1), "{}", stderr(&o));
    assert_eq!(findings(&o).len(), 2);
}

#[test]
fn import_rejects_several_inputs_for_other_languages_and_missing_inputs() {
    assert_eq!(
        run(&["import", "java", "a.json", "b.json"]).status.code(),
        Some(2)
    );
    assert_eq!(run(&["import", "java"]).status.code(), Some(2));
    assert_eq!(
        run(&["import", "cobol", &sample("rust/leakdemo.json")])
            .status
            .code(),
        Some(2)
    );
}
