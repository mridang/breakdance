//! Unit tests for `extension`, kept beside the code they check.

use super::*;
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use crate::ir::rules::core::shape::Shape;
use std::collections::{BTreeMap, BTreeSet};

/// A public function named `f` whose shape stores the given attributes.
fn with(attributes: &[(&str, &str)]) -> Symbol {
    let row = SymbolRow {
        id: 1,
        qualified: "pkg.f".into(),
        name: "f".into(),
        kind: None,
        source_kind: "function".into(),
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
    let attributes: BTreeMap<String, String> = attributes
        .iter()
        .map(|(key, value)| (key.to_string(), value.to_string()))
        .collect();
    let shape = Shape::new(BTreeSet::new(), Vec::new(), Vec::new(), attributes);
    Symbol::new(row, None, false, Vec::new()).with_shape(shape)
}

#[test]
fn a_stored_list_is_read_back_in_order() {
    let symbol = with(&[("ext.target_features", "[\"avx2\",\"fma\"]")]);
    assert_eq!(Extension::list(&symbol, "target_features"), ["avx2", "fma"]);
}

#[test]
fn a_missing_list_is_empty() {
    assert!(Extension::list(&with(&[]), "target_features").is_empty());
}

#[test]
fn a_stored_text_is_read_without_its_quotes() {
    let symbol = with(&[("ext.struct_kind", "\"unit\"")]);
    assert_eq!(
        Extension::text(&symbol, "struct_kind").as_deref(),
        Some("unit")
    );
}
