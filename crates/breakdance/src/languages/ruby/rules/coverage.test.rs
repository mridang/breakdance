//! Unit tests for the Ruby coverage of the complete comparison, kept beside the code they check.

use super::*;
use crate::ir::rules::core::change::SymbolPair;
use crate::ir::rules::core::field::{Field, FieldChange};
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

/// Whether the Ruby coverage counts losing the supertype `before` as safe for a class whose
/// superclass changed from `before` to `after`.
fn losing_is_safe(before: &str, after: &str) -> bool {
    let old = symbol("E", "Class", None, "public", Some(before));
    let new = symbol("E", "Class", None, "public", Some(after));
    let change = Change::of(
        side(vec![symbol("E", "Class", None, "public", Some(before))]),
        side(vec![symbol("E", "Class", None, "public", Some(after))]),
    );
    let field = FieldChange::new(Field::SupertypeRemoved, format!("extends {before}"), "");
    let pair = SymbolPair {
        old: &old,
        new: &new,
    };
    Ruby::safe_in(&field, pair, &change)
}

#[test]
fn losing_a_superclass_that_the_new_one_inherits_from_is_safe() {
    assert!(losing_is_safe("StandardError", "RuntimeError"));
}

#[test]
fn losing_a_superclass_that_the_new_one_does_not_inherit_from_is_not_safe() {
    assert!(!losing_is_safe("RuntimeError", "StandardError"));
    assert!(!losing_is_safe("StandardError", "Other"));
}

/// A method with one parameter of the given kind and optionality.
fn method_taking(kind: &str, name: &str, optional: bool) -> Symbol {
    let param = crate::ir::rules::core::param::Param::new(0, name.into(), None).with_passing(
        optional,
        kind.into(),
        None,
    );
    let shape = Shape::new(BTreeSet::new(), Vec::new(), Vec::new(), BTreeMap::new());
    let mut row = SymbolRow {
        id: 1,
        qualified: "C#m".into(),
        name: "m".into(),
        kind: Some("Method".into()),
        source_kind: "Method".into(),
        visibility: Some("public".into()),
        internal: false,
        deprecated: false,
        parent_id: None,
        parent_name: Some("C".into()),
        value: None,
        type_text: None,
        file: None,
        line: None,
    };
    row.id = 1;
    Symbol::new(row, None, false, vec![param]).with_shape(shape)
}

/// Whether the Ruby coverage counts a parameter changing from `before` to `after` as safe.
fn passing_is_safe(before: &str, after: &str) -> bool {
    let old = method_taking(before, "a", false);
    let new = method_taking(after, "args", true);
    let change = Change::of(side(vec![]), side(vec![]));
    let field = FieldChange::new(Field::ParamPassing(0), before, after);
    Ruby::safe_in(
        &field,
        SymbolPair {
            old: &old,
            new: &new,
        },
        &change,
    )
}

#[test]
fn a_parameter_replaced_by_a_catch_all_that_accepts_it_is_safe() {
    assert!(passing_is_safe("positional", "variadic"));
    assert!(passing_is_safe("keyword_only", "keyword_variadic"));
}

#[test]
fn a_parameter_replaced_by_a_catch_all_that_rejects_it_is_not_safe() {
    assert!(!passing_is_safe("positional", "keyword_variadic"));
    assert!(!passing_is_safe("keyword_only", "variadic"));
}

/// A property or method `C#value` with the given visibility, modifier words, declared type, return
/// type and one parameter when `required_arg` names its kind.
fn accessor(
    kind: &str,
    visibility: &str,
    modifiers: &[&str],
    ty: Option<&str>,
    returns: Option<&str>,
    required_arg: bool,
) -> Symbol {
    named_accessor(
        "C#value",
        kind,
        visibility,
        modifiers,
        ty,
        returns,
        required_arg,
    )
}

/// Like `accessor`, under the qualified name.
fn named_accessor(
    qualified: &str,
    kind: &str,
    visibility: &str,
    modifiers: &[&str],
    ty: Option<&str>,
    returns: Option<&str>,
    required_arg: bool,
) -> Symbol {
    let params = if required_arg {
        vec![
            crate::ir::rules::core::param::Param::new(0, "x".into(), None).with_passing(
                false,
                "positional".into(),
                None,
            ),
        ]
    } else {
        vec![]
    };
    let shape = Shape::new(
        modifiers.iter().map(|word| word.to_string()).collect(),
        Vec::new(),
        Vec::new(),
        BTreeMap::new(),
    );
    let row = SymbolRow {
        id: 1,
        qualified: qualified.into(),
        name: "value".into(),
        kind: Some(kind.into()),
        source_kind: kind.into(),
        visibility: Some(visibility.into()),
        internal: false,
        deprecated: false,
        parent_id: None,
        parent_name: Some("C".into()),
        value: None,
        type_text: ty.map(String::from),
        file: None,
        line: None,
    };
    Symbol::new(row, Some(returns.map(String::from)), false, params).with_shape(shape)
}

/// Whether the Ruby coverage counts the field change between `old` and `new` as safe, when the new
/// snapshot declares the symbols `declared`.
fn reader_change_is_safe(
    field: Field,
    (before, after): (&str, &str),
    old: &Symbol,
    new: &Symbol,
    declared: Vec<Symbol>,
) -> bool {
    let change = Change::of(side(vec![]), side(declared));
    let field = FieldChange::new(field, before, after);
    Ruby::safe_in(&field, SymbolPair { old, new }, &change)
}

/// The `C#value=` writer method the new snapshot declares with the visibility.
fn writer(visibility: &str) -> Symbol {
    named_accessor("C#value=", "Method", visibility, &[], None, None, false)
}

#[test]
fn an_attr_reader_replaced_by_a_method_is_the_same_reader() {
    let old = accessor("Property", "public", &["readonly"], None, None, false);
    let new = accessor("Method", "public", &[], None, None, false);
    assert!(reader_change_is_safe(
        Field::Kind,
        ("Property", "Method"),
        &old,
        &new,
        vec![]
    ));
    assert!(reader_change_is_safe(
        Field::ModifierRemoved,
        ("readonly", ""),
        &old,
        &new,
        vec![]
    ));
}

#[test]
fn a_method_replaced_by_an_attr_reader_is_the_same_reader() {
    let old = accessor("Method", "public", &[], None, None, false);
    let new = accessor("Property", "public", &["readonly"], None, None, false);
    assert!(reader_change_is_safe(
        Field::Kind,
        ("Method", "Property"),
        &old,
        &new,
        vec![]
    ));
    assert!(reader_change_is_safe(
        Field::ModifierAdded,
        ("", "readonly"),
        &old,
        &new,
        vec![]
    ));
}

#[test]
fn an_accessor_replaced_by_a_reader_method_alone_is_still_a_change() {
    let old = accessor("Property", "public", &[], None, None, false);
    let new = accessor("Method", "public", &[], None, None, false);
    assert!(!reader_change_is_safe(
        Field::Kind,
        ("Property", "Method"),
        &old,
        &new,
        vec![]
    ));
}

#[test]
fn an_accessor_replaced_by_a_reader_and_a_writer_method_is_the_same_accessor() {
    let old = accessor("Property", "public", &[], None, None, false);
    let new = accessor("Method", "public", &[], None, None, false);
    let kind =
        |declared| reader_change_is_safe(Field::Kind, ("Property", "Method"), &old, &new, declared);
    assert!(kind(vec![writer("public")]));
    assert!(!kind(vec![writer("private")]));
}

#[test]
fn a_reader_replaced_by_a_method_that_needs_an_argument_is_still_a_change() {
    let old = accessor("Property", "public", &["readonly"], None, None, false);
    let new = accessor("Method", "public", &[], None, None, true);
    assert!(!reader_change_is_safe(
        Field::Kind,
        ("Property", "Method"),
        &old,
        &new,
        vec![]
    ));
}

#[test]
fn a_write_only_attribute_replaced_by_a_reader_method_is_still_a_change() {
    let old = accessor("Property", "public", &["writeonly"], None, None, false);
    let new = accessor("Method", "public", &[], None, None, false);
    assert!(!reader_change_is_safe(
        Field::Kind,
        ("Property", "Method"),
        &old,
        &new,
        vec![]
    ));
}

#[test]
fn a_reader_replaced_by_a_private_method_is_still_a_change() {
    let old = accessor("Property", "public", &["readonly"], None, None, false);
    let new = accessor("Method", "private", &[], None, None, false);
    assert!(!reader_change_is_safe(
        Field::Kind,
        ("Property", "Method"),
        &old,
        &new,
        vec![]
    ));
}

#[test]
fn the_type_of_a_reader_moves_to_the_method_return_but_a_different_type_is_a_change() {
    let old = accessor(
        "Property",
        "public",
        &["readonly"],
        Some("String"),
        None,
        false,
    );
    let same = accessor("Method", "public", &[], None, Some("String"), false);
    let other = accessor("Method", "public", &[], None, Some("Integer"), false);
    let safe = |field, pair: (&str, &str), new: &Symbol| {
        reader_change_is_safe(field, pair, &old, new, vec![])
    };
    assert!(safe(Field::Type, ("String", ""), &same));
    assert!(safe(Field::Returns, ("", "String"), &same));
    assert!(!safe(Field::Type, ("String", ""), &other));
    assert!(!safe(Field::Returns, ("", "Integer"), &other));
}

#[test]
fn a_method_moved_to_an_included_module_is_not_removed() {
    let host = symbol("Host", "Class", None, "public", None).with_shape(Shape::new(
        BTreeSet::new(),
        vec![("includes".to_string(), "Mixin".to_string())],
        Vec::new(),
        BTreeMap::new(),
    ));
    let old = vec![
        symbol("Host", "Class", None, "public", None),
        symbol("Host#moves", "Method", Some("Host"), "public", None),
    ];
    let new = vec![
        host,
        symbol("Mixin", "Mixin", None, "public", None),
        symbol("Mixin#moves", "Method", Some("Mixin"), "public", None),
    ];
    assert!(removed(old, new).is_empty());
}
