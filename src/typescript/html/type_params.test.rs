//! Unit tests for `type_params`, kept beside the private code they check.

use super::*;

#[test]
fn html_type_parameters_keep_bounds_and_defaults() {
    let tp = TypeParams::parse("<T extends object = {}, U>");
    assert_eq!(tp.len(), 2);
    assert_eq!(tp[0].name, "T");
    assert_eq!(tp[0].bounds[0].text, "object");
    assert_eq!(tp[0].default.as_ref().unwrap().text, "{}");
    assert_eq!(tp[1].name, "U");
    assert!(tp[1].bounds.is_empty() && tp[1].default.is_none());
}
