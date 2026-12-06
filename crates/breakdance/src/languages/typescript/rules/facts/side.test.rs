//! Unit tests for `side`, kept beside the code they check.

use super::*;
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use crate::ir::vocab::SymbolKind;
use std::collections::HashMap;

/// A symbol as the core loads it: its kind, visibility, container and whether it is public API.
fn symbol(
    qualified: &str,
    kind: SymbolKind,
    visibility: &str,
    parent: Option<&str>,
    public_api: bool,
) -> Symbol {
    let row = SymbolRow {
        id: 1,
        qualified: qualified.into(),
        name: qualified.rsplit('.').next().unwrap_or(qualified).into(),
        kind: Some(kind.as_str().into()),
        source_kind: kind.as_str().to_lowercase(),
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
    Symbol::new(row, None, false, Vec::new()).with_public_api(public_api)
}

fn side(symbols: Vec<Symbol>) -> Side {
    Side::new(symbols, HashSet::new(), HashMap::new())
}

/// The paths of the members the old side reads as API, against a new side that keeps `Store`.
fn api_paths(symbols: Vec<Symbol>) -> Vec<String> {
    let old = side(symbols);
    let new = side(vec![symbol(
        "Store",
        SymbolKind::Class,
        "public",
        None,
        true,
    )]);
    old.public_members(&new).iter().map(|s| s.path()).collect()
}

#[test]
fn protected_member_of_an_exported_class_is_api() {
    let paths = api_paths(vec![
        symbol("Store", SymbolKind::Class, "public", None, true),
        symbol(
            "Store.load",
            SymbolKind::Method,
            "protected",
            Some("Store"),
            false,
        ),
    ]);
    assert_eq!(paths, [".Store", "Store.load"]);
}

#[test]
fn protected_member_of_an_unexported_class_is_not_api() {
    let paths = api_paths(vec![
        symbol("Store", SymbolKind::Class, "private", None, false),
        symbol(
            "Store.load",
            SymbolKind::Method,
            "protected",
            Some("Store"),
            false,
        ),
    ]);
    assert!(paths.is_empty());
}

#[test]
fn private_member_of_an_exported_class_is_not_api() {
    let paths = api_paths(vec![
        symbol("Store", SymbolKind::Class, "public", None, true),
        symbol(
            "Store.load",
            SymbolKind::Method,
            "private",
            Some("Store"),
            false,
        ),
    ]);
    assert_eq!(paths, [".Store"]);
}

#[test]
fn protected_member_needs_its_class_on_both_sides() {
    let symbols = vec![
        symbol("Store", SymbolKind::Class, "public", None, true),
        symbol(
            "Store.load",
            SymbolKind::Method,
            "protected",
            Some("Store"),
            false,
        ),
    ];
    let old = side(symbols);
    let new = side(vec![symbol(
        "Other",
        SymbolKind::Class,
        "public",
        None,
        true,
    )]);
    let paths: Vec<String> = old.public_members(&new).iter().map(|s| s.path()).collect();
    assert_eq!(paths, [".Store"]);
}
