//! Unit tests for `param`, kept beside the code they check.

use super::*;

fn with_default(default: Option<&str>) -> Param {
    Param::new(0, "retries".into(), Some("int".into())).with_passing(
        default.is_some(),
        "value".into(),
        default.map(String::from),
    )
}

#[test]
fn a_new_parameter_is_required_with_no_kind() {
    let param = Param::new(0, "a".into(), None);
    assert!(!param.is_optional());
    assert_eq!(param.kind(), "");
    assert_eq!(param.type_text(), None);
}

#[test]
fn with_passing_sets_how_the_parameter_is_passed() {
    let param = with_default(Some("3"));
    assert!(param.is_optional());
    assert_eq!(param.kind(), "value");
    assert_eq!(param.name(), "retries");
}

#[test]
fn only_two_different_written_defaults_differ() {
    assert!(with_default(Some("3")).default_differs_from(&with_default(Some("5"))));
    assert!(!with_default(Some("3")).default_differs_from(&with_default(Some("3"))));
    assert!(!with_default(None).default_differs_from(&with_default(Some("5"))));
}

#[test]
fn default_text_keeps_an_empty_default_as_written() {
    assert_eq!(with_default(Some("")).default_text(), Some(""));
    assert_eq!(with_default(None).default_text(), None);
}
