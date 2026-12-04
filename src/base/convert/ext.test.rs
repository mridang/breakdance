//! Unit tests for `ext`, kept beside the code they check.

use super::*;
use crate::model::{Kind, Symbol};
use serde_json::json;

/// A bare symbol to store entries on.
fn symbol() -> Symbol {
    Symbol::new("a.B", Kind::Class, "B")
}

#[test]
/// A text entry is stored as a JSON string under its key.
fn text_is_stored_as_a_string() {
    let s = Ext::new().text("k", "v").apply(symbol());
    assert_eq!(s.ext.get("k"), Some(&json!("v")));
}

#[test]
/// An absent optional text leaves its key out of the map.
fn text_opt_leaves_out_an_absent_value() {
    let s = Ext::new().text_opt("k", None::<String>).apply(symbol());
    assert!(s.ext.is_empty());
}

#[test]
/// A present optional text is stored under its key.
fn text_opt_stores_a_present_value() {
    let s = Ext::new().text_opt("k", Some("v")).apply(symbol());
    assert_eq!(s.ext.get("k"), Some(&json!("v")));
}

#[test]
/// A flag is stored as `true` when it is on.
fn flag_is_stored_when_on() {
    let s = Ext::new().flag("on", true).apply(symbol());
    assert_eq!(s.ext.get("on"), Some(&json!(true)));
}

#[test]
/// A flag that is off leaves its key out of the map.
fn flag_is_left_out_when_off() {
    let s = Ext::new().flag("off", false).apply(symbol());
    assert!(!s.ext.contains_key("off"));
}

#[test]
/// A list of texts is stored as a JSON array, in order.
fn texts_are_stored_as_an_array_in_order() {
    let s = Ext::new()
        .texts("list", vec!["x".into(), "y".into()])
        .apply(symbol());
    assert_eq!(s.ext.get("list"), Some(&json!(["x", "y"])));
}

#[test]
/// Any JSON value is stored as given.
fn value_is_stored_as_given() {
    let s = Ext::new().value("obj", json!({"n": 1})).apply(symbol());
    assert_eq!(s.ext.get("obj"), Some(&json!({"n": 1})));
}

#[test]
/// A later entry under the same key replaces the earlier one.
fn later_entry_replaces_earlier_under_the_same_key() {
    let s = Ext::new().text("k", "1").text("k", "2").apply(symbol());
    assert_eq!(s.ext.get("k"), Some(&json!("2")));
}

#[test]
/// Applying entries replaces a value the symbol already holds under the same key, and keeps its
/// other entries.
fn apply_replaces_existing_key_and_keeps_others() {
    let before = Ext::new()
        .text("k", "old")
        .text("other", "kept")
        .apply(symbol());
    let after = Ext::new().text("k", "new").apply(before);
    assert_eq!(after.ext.get("k"), Some(&json!("new")));
    assert_eq!(after.ext.get("other"), Some(&json!("kept")));
}
