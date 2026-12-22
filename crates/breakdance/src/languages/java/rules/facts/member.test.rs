//! Unit tests for `member`, kept beside the code they check.

use super::*;
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use crate::ir::rules::core::shape::Shape;
use std::collections::BTreeMap;

/// A public type of the given snapshot kind, declared with `java_kind` when it has one.
fn declared(kind: &str, java_kind: Option<&str>) -> Symbol {
    let row = SymbolRow {
        id: 1,
        qualified: "p.K".into(),
        name: "K".into(),
        kind: Some(format!("{}{}", kind[..1].to_uppercase(), &kind[1..])),
        source_kind: kind.into(),
        visibility: Some("public".into()),
        internal: false,
        deprecated: false,
        parent_id: None,
        parent_name: None,
        value: None,
        type_text: None,
        file: None,
        line: None,
    };
    let attributes: BTreeMap<String, String> = java_kind
        .map(|word| ("ext.java_kind".to_string(), format!("\"{word}\"")))
        .into_iter()
        .collect();
    let shape = Shape::new(Default::default(), Vec::new(), Vec::new(), attributes);
    Symbol::new(row, None, false, Vec::new()).with_shape(shape)
}

#[test]
fn a_record_is_declared_as_a_record_and_other_types_as_their_kind() {
    assert_eq!(declared("class", Some("record")).declared_kind(), "record");
    assert_eq!(declared("class", Some("class")).declared_kind(), "class");
    assert_eq!(declared("interface", None).declared_kind(), "interface");
}

#[test]
fn a_class_that_becomes_a_record_or_an_interface_changed_kind() {
    let class = declared("class", Some("class"));
    assert!(class.changed_kind(&declared("class", Some("record"))));
    assert!(class.changed_kind(&declared("interface", Some("interface"))));
    assert!(!class.changed_kind(&declared("class", Some("class"))));
    assert!(!class.changed_kind(&declared("class", None)));
}
