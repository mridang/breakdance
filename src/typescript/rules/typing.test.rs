//! Unit tests for `typing`, kept beside the private code they check.

use super::*;

#[test]
fn assignable_accepts_literal_unions_and_rejects_unrelated_types() {
    assert!(assignable("\"a\" | \"b\"", "string"));
    assert!(assignable("string", "string | number"));
    assert!(assignable("1", "number"));
    assert!(!assignable("string", "number"));
    assert!(!assignable("string | number", "string"));
    assert!(!assignable("Map<string, number>", "Map<string, string>"));
}
