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

#[test]
/// An optional value that is present is stored under its key.
fn opt_value_stores_a_present_value() {
    let s = Ext::new().opt_value("k", Some(json!(3))).apply(symbol());
    assert_eq!(s.ext.get("k"), Some(&json!(3)));
}

#[test]
/// An optional value that is absent leaves its key out of the map, not stored as `null`.
fn opt_value_leaves_out_an_absent_value() {
    let s = Ext::new().opt_value("k", None).apply(symbol());
    assert!(!s.ext.contains_key("k"));
}

#[test]
/// A value set under a true condition is stored under its key.
fn when_stores_the_value_when_the_condition_holds() {
    let s = Ext::new().when(true, "k", json!("v")).apply(symbol());
    assert_eq!(s.ext.get("k"), Some(&json!("v")));
}

#[test]
/// A value set under a false condition leaves its key out of the map.
fn when_leaves_out_the_value_when_the_condition_fails() {
    let s = Ext::new().when(false, "k", json!("v")).apply(symbol());
    assert!(!s.ext.contains_key("k"));
}

#[test]
/// The first merged value is stored as it is, without being wrapped in a list.
fn merge_keeps_the_first_value() {
    let s = Ext::new().merge("k", json!("a")).apply(symbol());
    assert_eq!(s.ext.get("k"), Some(&json!("a")));
}

#[test]
/// A later merged value that differs turns the entry into a list of both values, in order.
fn merge_turns_a_different_later_value_into_a_list() {
    let s = Ext::new()
        .merge("k", json!("a"))
        .merge("k", json!("b"))
        .apply(symbol());
    assert_eq!(s.ext.get("k"), Some(&json!(["a", "b"])));
}

#[test]
/// Merged members are deduplicated, keeping each member at its first position.
fn merge_deduplicates_members_in_first_seen_order() {
    let s = Ext::new()
        .merge("k", json!("a"))
        .merge("k", json!("b"))
        .merge("k", json!("a"))
        .merge("k", json!("c"))
        .apply(symbol());
    assert_eq!(s.ext.get("k"), Some(&json!(["a", "b", "c"])));
}

#[test]
/// Merging a value equal to the stored one keeps the entry as a single value.
fn merge_of_the_same_value_stays_a_single_value() {
    let s = Ext::new()
        .merge("k", json!("a"))
        .merge("k", json!("a"))
        .apply(symbol());
    assert_eq!(s.ext.get("k"), Some(&json!("a")));
}
