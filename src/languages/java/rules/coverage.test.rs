//! Unit tests for the Java coverage of the complete comparison, kept beside the code they check.

use super::*;
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use crate::ir::rules::core::shape::Shape;
use crate::ir::rules::core::side::Side;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// A symbol with a qualified name, an optional parent and a visibility word.
fn symbol(qualified: &str, parent: Option<&str>, visibility: &str) -> Symbol {
    let row = SymbolRow {
        id: 1,
        qualified: qualified.into(),
        name: qualified
            .rsplit(['.', '#'])
            .next()
            .unwrap_or(qualified)
            .into(),
        kind: None,
        source_kind: "method".into(),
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
    Symbol::new(row, Some(None), false, Vec::new()).with_shape(Shape::default())
}

/// A public type that extends the named supertypes.
fn subtype(qualified: &str, extends: &[&str]) -> Symbol {
    let names: BTreeSet<String> = extends.iter().map(|name| name.to_string()).collect();
    let relations: Vec<(String, String)> = extends
        .iter()
        .map(|name| ("extends".to_string(), name.to_string()))
        .collect();
    let shape = Shape::new(BTreeSet::new(), relations, Vec::new(), BTreeMap::new())
        .with_supertype_names(names);
    symbol(qualified, None, "public").with_shape(shape)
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

/// The qualified names of the symbols the Java coverage counts as removed.
fn removed(old: Vec<Symbol>, new: Vec<Symbol>) -> Vec<String> {
    let change = Change::of(side(old), side(new));
    Java::removed(&change)
        .into_iter()
        .map(|symbol| symbol.qualified().to_string())
        .collect()
}

#[test]
fn a_method_pulled_up_into_a_supertype_is_not_removed() {
    let old = vec![
        symbol("p.Child", None, "public"),
        symbol("p.Child#pulled()", Some("p.Child"), "public"),
    ];
    let new = vec![
        symbol("p.Base", None, "public"),
        symbol("p.Base#pulled()", Some("p.Base"), "public"),
        subtype("p.Child", &["p.Base"]),
    ];
    assert!(removed(old, new).is_empty());
}

#[test]
fn a_method_the_class_no_longer_inherits_is_removed() {
    let old = vec![
        symbol("p.Child", None, "public"),
        symbol("p.Child#pulled()", Some("p.Child"), "public"),
    ];
    let new = vec![subtype("p.Child", &[])];
    assert_eq!(removed(old, new), ["p.Child#pulled()"]);
}

#[test]
fn a_method_the_supertype_only_has_privately_is_removed() {
    let old = vec![
        symbol("p.Child", None, "public"),
        symbol("p.Child#pulled()", Some("p.Child"), "public"),
    ];
    let new = vec![
        symbol("p.Base", None, "public"),
        symbol("p.Base#pulled()", Some("p.Base"), "private"),
        subtype("p.Child", &["p.Base"]),
    ];
    assert_eq!(removed(old, new), ["p.Child#pulled()"]);
}
