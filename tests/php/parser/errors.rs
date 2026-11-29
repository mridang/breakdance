//! Malformed input is an error.

use super::*;

#[test]
fn malformed_input_errors() {
    assert!(adapt("not json").is_err());
    assert!(adapt("{}").is_err());
}
