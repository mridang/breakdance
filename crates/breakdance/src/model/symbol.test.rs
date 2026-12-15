//! Unit tests for `symbol`, kept beside the code they check.

use super::*;

#[test]
fn a_location_with_a_line_serialises_as_it_always_has() {
    let location = Location {
        linked: false,
        file: "src/a.ts".into(),
        line: Some(3),
    };
    assert_eq!(
        serde_json::to_string(&location).unwrap(),
        r#"{"file":"src/a.ts","line":3}"#
    );
}

#[test]
fn a_file_only_location_leaves_the_line_out() {
    let location = Location {
        linked: false,
        file: "README.md".into(),
        line: None,
    };
    assert_eq!(
        serde_json::to_string(&location).unwrap(),
        r#"{"file":"README.md"}"#
    );
}

#[test]
fn a_location_without_a_line_key_reads_as_file_only() {
    let location: Location = serde_json::from_str(r#"{"file":"README.md"}"#).unwrap();
    assert_eq!(location.line, None);
    assert_eq!(location.file, "README.md");
}
