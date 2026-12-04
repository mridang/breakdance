//! Unit tests for `member`, kept beside the code they check.

use super::*;
use crate::base::html::spec::Value;

#[test]
fn new_keeps_the_kind_and_the_values() {
    let values: Values = vec![("name", Value::Text("get".to_string()))]
        .into_iter()
        .collect();
    let member = Member::new("method", values.clone());
    assert_eq!(member.kind, "method");
    assert_eq!(member.values, values);
}
