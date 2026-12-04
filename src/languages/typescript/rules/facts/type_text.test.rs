//! Unit tests for `type_text`, kept beside the private code they check.

use super::*;

#[test]
fn assignable_accepts_literal_unions_and_rejects_unrelated_types() {
    let fits = |src: &str, dst: &str| TypeText::new(src).assignable_to(&TypeText::new(dst));
    assert!(fits("\"a\" | \"b\"", "string"));
    assert!(fits("string", "string | number"));
    assert!(fits("1", "number"));
    assert!(!fits("string", "number"));
    assert!(!fits("string | number", "string"));
    assert!(!fits("Map<string, number>", "Map<string, string>"));
}
