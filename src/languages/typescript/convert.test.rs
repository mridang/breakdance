//! Unit tests for `convert`, kept beside the code they check.

use super::*;

#[test]
fn repeated_claims_are_suffixed_in_page_order() {
    let claims = vec![
        Some("f()".to_string()),
        None,
        Some("f()".to_string()),
        Some("f()".to_string()),
    ];
    let ids = suffixed(&claims);
    assert_eq!(ids.get(&0).map(String::as_str), Some("f()"));
    assert_eq!(ids.get(&2).map(String::as_str), Some("f()~2"));
    assert_eq!(ids.get(&3).map(String::as_str), Some("f()~3"));
    assert!(!ids.contains_key(&1));
}
