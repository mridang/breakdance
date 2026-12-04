use super::*;

#[test]
fn verify_names_the_unrepresented_json_keys_of_a_sample() {
    let raw = std::fs::read_to_string(path("tests/fixtures/dart/samples/leakdemo.json")).unwrap();
    let mut json: serde_json::Value = serde_json::from_str(&raw).unwrap();
    json["classes"][0]["zz_unmapped_field"] = serde_json::json!("not stored");
    let copy = std::env::temp_dir().join("super-ast-verify-unmapped.json");
    std::fs::write(&copy, json.to_string()).unwrap();
    let o = run(&["verify", copy.to_str().unwrap(), "dart"]);
    let out = stdout(&o);
    assert!(out.contains("JSON leaves unrepresented"), "{out}");
    assert!(out.contains("zz_unmapped_field"), "{out}");
    assert_eq!(o.status.code(), Some(1));
}

#[test]
fn verify_reads_a_stored_revision() {
    let db = imported("verify.db");
    let o = run(&["verify", "--db", &db, "--revision", "1"]);
    assert!(
        stdout(&o).starts_with("dart (revision 1)"),
        "{}",
        stdout(&o)
    );
}
