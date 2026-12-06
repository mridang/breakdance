//! Unit tests for the .NET coverage of the complete comparison, kept beside the code they check.

use super::*;
use crate::ir::rules::core::param::Param;
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use crate::ir::rules::core::shape::Shape;
use crate::ir::rules::core::side::Side;
use std::collections::{HashMap, HashSet};

/// A public or internal method with a return type and parameters.
fn method(qualified: &str, visibility: &str, returns: &str, params: Vec<Param>) -> Symbol {
    let row = SymbolRow {
        id: 1,
        qualified: qualified.into(),
        name: "Run".into(),
        kind: None,
        source_kind: "method".into(),
        visibility: Some(visibility.into()),
        internal: false,
        deprecated: false,
        parent_id: None,
        parent_name: Some("Lib.Widget".into()),
        value: None,
        type_text: None,
        file: None,
        line: None,
    };
    Symbol::new(row, Some(Some(returns.into())), false, params).with_shape(Shape::default())
}

/// A parameter at a position, of a type, required or optional.
fn param(position: i64, name: &str, type_text: &str, optional: bool) -> Param {
    Param::new(position, name.into(), Some(type_text.into())).with_passing(
        optional,
        String::new(),
        None,
    )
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

/// The qualified names of the symbols the .NET coverage counts as removed.
fn removed(old: Vec<Symbol>, new: Vec<Symbol>) -> Vec<String> {
    let change = Change::of(side(old), side(new));
    Dotnet::removed(&change)
        .into_iter()
        .map(|symbol| symbol.qualified().to_string())
        .collect()
}

#[test]
fn an_overload_that_gains_an_optional_parameter_is_not_removed() {
    let old = vec![method(
        "Lib.Widget#Run(System.Int32)",
        "public",
        "System.Void",
        vec![param(0, "n", "System.Int32", false)],
    )];
    let new = vec![method(
        "Lib.Widget#Run(System.Int32,System.Boolean)",
        "public",
        "System.Void",
        vec![
            param(0, "n", "System.Int32", false),
            param(1, "force", "System.Boolean", true),
        ],
    )];
    assert!(removed(old, new).is_empty());
}

#[test]
fn an_overload_that_gains_a_required_parameter_is_removed() {
    let old = vec![method(
        "Lib.Widget#Run(System.Int32)",
        "public",
        "System.Void",
        vec![param(0, "n", "System.Int32", false)],
    )];
    let new = vec![method(
        "Lib.Widget#Run(System.Int32,System.Boolean)",
        "public",
        "System.Void",
        vec![
            param(0, "n", "System.Int32", false),
            param(1, "force", "System.Boolean", false),
        ],
    )];
    assert_eq!(removed(old, new), vec!["Lib.Widget#Run(System.Int32)"]);
}

#[test]
fn an_overload_whose_first_parameter_changed_type_is_removed() {
    let old = vec![method(
        "Lib.Widget#Run(System.Int32)",
        "public",
        "System.Void",
        vec![param(0, "n", "System.Int32", false)],
    )];
    let new = vec![method(
        "Lib.Widget#Run(System.Int64,System.Boolean)",
        "public",
        "System.Void",
        vec![
            param(0, "n", "System.Int64", false),
            param(1, "force", "System.Boolean", true),
        ],
    )];
    assert_eq!(removed(old, new), vec!["Lib.Widget#Run(System.Int32)"]);
}

#[test]
fn an_overload_pairs_with_the_widened_overload_that_replaces_it() {
    let old = vec![method(
        "Lib.Widget#Run(System.Int32)",
        "public",
        "System.Void",
        vec![param(0, "n", "System.Int32", false)],
    )];
    let new = vec![method(
        "Lib.Widget#Run(System.Int32,System.Boolean)",
        "public",
        "System.Void",
        vec![
            param(0, "n", "System.Int32", false),
            param(1, "force", "System.Boolean", true),
        ],
    )];
    let change = Change::of(side(old), side(new));
    let pairs: Vec<(String, String)> = Dotnet::pairs(&change)
        .into_iter()
        .map(|pair| {
            (
                pair.old.qualified().to_string(),
                pair.new.qualified().to_string(),
            )
        })
        .collect();
    assert_eq!(
        pairs,
        vec![(
            "Lib.Widget#Run(System.Int32)".to_string(),
            "Lib.Widget#Run(System.Int32,System.Boolean)".to_string()
        )]
    );
}

#[test]
fn a_widened_overload_narrowed_to_internal_is_a_change() {
    let old = vec![method(
        "Lib.Widget#Run(System.Int32)",
        "public",
        "System.Void",
        vec![param(0, "n", "System.Int32", false)],
    )];
    let new = vec![method(
        "Lib.Widget#Run(System.Int32,System.Boolean)",
        "internal",
        "System.Void",
        vec![
            param(0, "n", "System.Int32", false),
            param(1, "force", "System.Boolean", true),
        ],
    )];
    let change = Change::of(side(old), side(new));
    let pairs = Dotnet::pairs(&change);
    let unsafe_fields: Vec<FieldChange> = FieldChange::between(pairs[0].old, pairs[0].new)
        .into_iter()
        .filter(|field| !Dotnet::safe(field, pairs[0]))
        .collect();
    assert!(
        unsafe_fields
            .iter()
            .any(|field| *field.field() == Field::Visibility)
    );
}

#[test]
fn a_return_type_change_of_a_widened_overload_is_not_counted_as_breaking() {
    let old = vec![method(
        "Lib.Widget#Run(System.Int32)",
        "public",
        "System.Int32",
        vec![param(0, "n", "System.Int32", false)],
    )];
    let new = vec![method(
        "Lib.Widget#Run(System.Int32,System.Boolean)",
        "public",
        "System.Int64",
        vec![
            param(0, "n", "System.Int32", false),
            param(1, "force", "System.Boolean", true),
        ],
    )];
    let change = Change::of(side(old), side(new));
    let pairs = Dotnet::pairs(&change);
    let fields = FieldChange::between(pairs[0].old, pairs[0].new);
    assert!(fields.iter().any(|field| *field.field() == Field::Returns));
    assert!(fields.iter().all(|field| Dotnet::safe(field, pairs[0])));
}
