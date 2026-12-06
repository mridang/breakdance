//! Unit tests for `page_values`, kept beside the code they check.

use super::*;
use crate::base::html::spec::Value;

/// A page with two methods and a field, in that document order.
fn sample() -> PageValues {
    let member = |kind: &'static str, name: &str| {
        Member::new(
            kind,
            vec![("name", Value::Text(name.to_string()))]
                .into_iter()
                .collect(),
        )
    };
    PageValues {
        own: Values::default(),
        members: vec![
            member("method", "get"),
            member("field", "SIZE"),
            member("method", "put"),
        ],
    }
}

#[test]
fn of_kind_keeps_only_that_kind_in_document_order() {
    let page = sample();
    let names: Vec<_> = page
        .of_kind("method")
        .iter()
        .map(|member| member.values.text("name").unwrap_or_default().to_string())
        .collect();
    assert_eq!(names, vec!["get".to_string(), "put".to_string()]);
}

#[test]
fn of_kind_is_empty_for_a_kind_the_page_lacks() {
    assert!(sample().of_kind("constructor").is_empty());
}
