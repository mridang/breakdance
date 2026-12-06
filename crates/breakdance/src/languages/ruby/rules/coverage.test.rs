//! Unit tests for the Ruby coverage of the complete comparison, kept beside the code they check.

use super::*;
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use crate::ir::rules::core::shape::Shape;
use crate::ir::rules::core::side::Side;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// A symbol of the given source kind, with its parent, visibility and an optional superclass.
fn symbol(
    qualified: &str,
    source_kind: &str,
    parent: Option<&str>,
    visibility: &str,
    superclass: Option<&str>,
) -> Symbol {
    let row = SymbolRow {
        id: 1,
        qualified: qualified.into(),
        name: qualified
            .rsplit(['#', '.', ':'])
            .next()
            .unwrap_or(qualified)
            .into(),
        kind: Some(source_kind.into()),
        source_kind: source_kind.into(),
        visibility: Some(visibility.into()),
        internal: false,
        deprecated: false,
        parent_id: None,
        parent_name: parent.map(String::from),
        value: None,
        type_text: None,
        file: None,
        line: None,
    };
    let attributes: BTreeMap<String, String> = superclass
        .map(|name| ("ext.superclass".to_string(), format!("\"{name}\"")))
        .into_iter()
        .collect();
    let shape = Shape::new(BTreeSet::new(), Vec::new(), Vec::new(), attributes);
    Symbol::new(row, None, false, Vec::new()).with_shape(shape)
}

/// A side holding the symbols; a symbol is public when its visibility is.
fn side(symbols: Vec<Symbol>) -> Side {
    let public: HashSet<String> = symbols
        .iter()
        .filter(|s| s.visibility_text() == Some("public"))
        .map(|s| s.qualified().to_string())
        .collect();
    Side::new(symbols, public, HashMap::new())
}

/// The qualified names of the symbols the Ruby coverage counts as removed.
fn removed(old: Vec<Symbol>, new: Vec<Symbol>) -> Vec<String> {
    let change = Change::of(side(old), side(new));
    Ruby::removed(&change)
        .into_iter()
        .map(|symbol| symbol.qualified().to_string())
        .collect()
}

#[test]
fn a_method_moved_to_a_superclass_is_not_removed() {
    let old = vec![
        symbol("Client", "Class", None, "public", None),
        symbol("Client#hello", "Method", Some("Client"), "public", None),
    ];
    let new = vec![
        symbol("Base", "Class", None, "public", None),
        symbol("Base#hello", "Method", Some("Base"), "public", None),
        symbol("Client", "Class", None, "public", Some("Base")),
    ];
    assert!(removed(old, new).is_empty());
}

#[test]
fn a_method_the_superclass_only_has_privately_is_removed() {
    let old = vec![
        symbol("Client", "Class", None, "public", None),
        symbol("Client#hello", "Method", Some("Client"), "public", None),
    ];
    let new = vec![
        symbol("Base", "Class", None, "public", None),
        symbol("Base#hello", "Method", Some("Base"), "private", None),
        symbol("Client", "Class", None, "public", Some("Base")),
    ];
    assert_eq!(removed(old, new), vec!["Client#hello".to_string()]);
}

#[test]
fn a_method_nothing_provides_is_removed() {
    let old = vec![
        symbol("Client", "Class", None, "public", None),
        symbol("Client#bye", "Method", Some("Client"), "public", None),
    ];
    let new = vec![symbol("Client", "Class", None, "public", None)];
    assert_eq!(removed(old, new), vec!["Client#bye".to_string()]);
}
