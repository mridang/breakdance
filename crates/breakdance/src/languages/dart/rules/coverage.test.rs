//! Unit tests for the Dart coverage of the complete comparison, kept beside the code they check.

use super::*;
use crate::ir::rules::core::field::{Field, FieldChange};
use crate::ir::rules::core::param::Param;
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use crate::ir::rules::core::shape::Shape;
use crate::ir::rules::core::side::Side;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// A public symbol with a qualified name, an optional parent, an optional written type, an
/// optional return type and its parameters.
fn symbol(
    qualified: &str,
    parent: Option<&str>,
    type_text: Option<&str>,
    returns: Option<&str>,
    params: Vec<Param>,
) -> Symbol {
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
        visibility: Some("public".into()),
        internal: false,
        deprecated: false,
        parent_id: None,
        parent_name: parent.map(String::from),
        value: None,
        type_text: type_text.map(String::from),
        file: None,
        line: None,
    };
    let signature = returns.map(|text| Some(text.to_string()));
    Symbol::new(row, signature, false, params).with_shape(Shape::default())
}

/// A positional or named parameter at a position, with its written type.
fn param(position: i64, name: &str, type_text: &str, kind: &str, optional: bool) -> Param {
    Param::new(position, name.into(), Some(type_text.into())).with_passing(
        optional,
        kind.into(),
        None,
    )
}

/// A side holding the symbols, all public.
fn side(symbols: Vec<Symbol>) -> Side {
    let public: HashSet<String> = symbols.iter().map(|s| s.qualified().to_string()).collect();
    Side::new(symbols, public, HashMap::<String, BTreeSet<String>>::new())
}

/// Whether the Dart coverage judges the one field of the given kind that differs for the symbol
/// `name` between the old and new versions as safe. The field must differ, or the check panics.
fn judged(old: Vec<Symbol>, new: Vec<Symbol>, name: &str, field: Field) -> bool {
    let change = Change::of(side(old), side(new));
    let before = change.old().get(name).expect("old symbol");
    let after = change.new().get(name).expect("new symbol");
    let found = FieldChange::between(before, after)
        .into_iter()
        .find(|change| *change.field() == field)
        .expect("the field differs");
    let pair = SymbolPair {
        old: before,
        new: after,
    };
    Dart::safe_in(&found, pair, &change)
}

#[test]
fn a_removed_tostring_the_class_still_has_through_object_is_not_removed() {
    let old = vec![
        symbol("p.A", None, None, None, Vec::new()),
        symbol(
            "p.A.toString",
            Some("p.A"),
            None,
            Some("String"),
            Vec::new(),
        ),
    ];
    let new = vec![symbol("p.A", None, None, None, Vec::new())];
    let change = Change::of(side(old), side(new));
    assert!(Dart::removed(&change).is_empty());
}

#[test]
fn a_removed_method_the_class_does_not_inherit_is_removed() {
    let old = vec![
        symbol("p.A", None, None, None, Vec::new()),
        symbol("p.A.run", Some("p.A"), None, Some("void"), Vec::new()),
    ];
    let new = vec![symbol("p.A", None, None, None, Vec::new())];
    let change = Change::of(side(old), side(new));
    let removed: Vec<&str> = Dart::removed(&change)
        .into_iter()
        .map(|s| s.qualified())
        .collect();
    assert_eq!(removed, ["p.A.run"]);
}

#[test]
fn a_return_that_narrows_is_safe() {
    let old = vec![symbol("p.f", None, None, Some("num"), Vec::new())];
    let new = vec![symbol("p.f", None, None, Some("int"), Vec::new())];
    assert!(judged(old, new, "p.f", Field::Returns));
}

#[test]
fn a_return_that_leaves_dynamic_is_breaking() {
    let old = vec![symbol("p.f", None, None, Some("dynamic"), Vec::new())];
    let new = vec![symbol("p.f", None, None, Some("Object?"), Vec::new())];
    assert!(!judged(old, new, "p.f", Field::Returns));
}

#[test]
fn a_field_that_leaves_dynamic_is_breaking_for_its_readers() {
    let old = vec![symbol("p.A.field", None, Some("dynamic"), None, Vec::new())];
    let new = vec![symbol("p.A.field", None, Some("Object?"), None, Vec::new())];
    assert!(!judged(old, new, "p.A.field", Field::Type));
}

#[test]
fn a_parameter_that_widens_is_safe() {
    let old = vec![symbol(
        "p.f",
        None,
        None,
        None,
        vec![param(0, "x", "String", "positional", false)],
    )];
    let new = vec![symbol(
        "p.f",
        None,
        None,
        None,
        vec![param(0, "x", "String?", "positional", false)],
    )];
    assert!(judged(old, new, "p.f", Field::ParamType(0)));
}

#[test]
fn a_named_parameter_that_only_moved_position_is_safe() {
    let old = vec![symbol(
        "p.f",
        None,
        None,
        None,
        vec![
            param(0, "a", "int?", "keyword_only", true),
            param(1, "b", "String?", "keyword_only", true),
        ],
    )];
    let new = vec![symbol(
        "p.f",
        None,
        None,
        None,
        vec![
            param(0, "z", "double?", "keyword_only", true),
            param(1, "a", "int?", "keyword_only", true),
            param(2, "b", "String?", "keyword_only", true),
        ],
    )];
    assert!(judged(old, new, "p.f", Field::ParamType(0)));
}

#[test]
fn a_parameter_whose_type_narrows_is_breaking() {
    let old = vec![symbol(
        "p.f",
        None,
        None,
        None,
        vec![param(0, "x", "String?", "positional", false)],
    )];
    let new = vec![symbol(
        "p.f",
        None,
        None,
        None,
        vec![param(0, "x", "String", "positional", false)],
    )];
    assert!(!judged(old, new, "p.f", Field::ParamType(0)));
}

/// A member with its source kind, written type, return type and modifier words, as a field, a
/// getter or a setter is recorded.
fn member(
    qualified: &str,
    source_kind: &str,
    type_text: Option<&str>,
    returns: Option<&str>,
    modifiers: &[&str],
) -> Symbol {
    let row = SymbolRow {
        id: 1,
        qualified: qualified.into(),
        name: qualified
            .rsplit(['.', '#'])
            .next()
            .unwrap_or(qualified)
            .into(),
        kind: (source_kind == "property").then(|| "Property".to_string()),
        source_kind: source_kind.into(),
        visibility: Some("public".into()),
        internal: false,
        deprecated: false,
        parent_id: None,
        parent_name: Some("p.A".into()),
        value: None,
        type_text: type_text.map(String::from),
        file: None,
        line: None,
    };
    let signature = returns.map(|text| Some(text.to_string()));
    let mods: BTreeSet<String> = modifiers.iter().map(|word| word.to_string()).collect();
    Symbol::new(row, signature, false, Vec::new()).with_shape(Shape::new(
        mods,
        Vec::new(),
        Vec::new(),
        BTreeMap::new(),
    ))
}

/// Whether every field that differs for the symbol `name` is judged safe.
fn every_change_safe(old: Vec<Symbol>, new: Vec<Symbol>, name: &str) -> bool {
    let change = Change::of(side(old), side(new));
    let before = change.old().get(name).expect("old symbol");
    let after = change.new().get(name).expect("new symbol");
    let pair = SymbolPair {
        old: before,
        new: after,
    };
    FieldChange::between(before, after)
        .iter()
        .all(|found| Dart::safe_in(found, pair, &change))
}

#[test]
fn a_field_that_becomes_a_getter_and_setter_of_the_same_type_is_safe() {
    let old = vec![member("p.A.debug", "field", Some("bool"), None, &[])];
    let new = vec![
        member(
            "p.A.debug",
            "property",
            Some("bool"),
            Some("bool"),
            &["get"],
        ),
        member("p.A.debug=", "property", Some("bool"), None, &["set"]),
    ];
    assert!(every_change_safe(old, new, "p.A.debug"));
}

#[test]
fn a_field_that_becomes_a_getter_alone_is_breaking() {
    let old = vec![member("p.A.debug", "field", Some("bool"), None, &[])];
    let new = vec![member(
        "p.A.debug",
        "property",
        Some("bool"),
        Some("bool"),
        &["get"],
    )];
    assert!(!every_change_safe(old, new, "p.A.debug"));
}

#[test]
fn a_getter_that_narrows_its_type_is_safe() {
    let old = vec![member(
        "p.A.size",
        "property",
        Some("num"),
        Some("num"),
        &["get"],
    )];
    let new = vec![member(
        "p.A.size",
        "property",
        Some("int"),
        Some("int"),
        &["get"],
    )];
    assert!(every_change_safe(old, new, "p.A.size"));
}

#[test]
fn a_setter_that_widens_its_value_type_is_safe() {
    let old = vec![member("p.A.size=", "property", Some("int"), None, &["set"])];
    let new = vec![member("p.A.size=", "property", Some("num"), None, &["set"])];
    assert!(every_change_safe(old, new, "p.A.size="));
}

/// A public symbol of the given kind with the modifier words.
fn modified(qualified: &str, kind: &str, words: &[&str]) -> Symbol {
    let row = SymbolRow {
        id: 1,
        qualified: qualified.into(),
        name: qualified.rsplit('.').next().unwrap_or(qualified).into(),
        kind: Some(kind.into()),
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
    let words = words.iter().map(|w| w.to_string()).collect();
    let shape = Shape::new(words, Vec::new(), Vec::new(), BTreeMap::new());
    Symbol::new(row, None, false, Vec::new()).with_shape(shape)
}

/// Whether the coverage judges gaining or losing the modifier on a symbol of the kind as safe.
fn modifier_safe(kind: &str, before: &[&str], after: &[&str], field: Field) -> bool {
    let old = vec![modified("p.A", kind, before)];
    let new = vec![modified("p.A", kind, after)];
    judged(old, new, "p.A", field)
}

#[test]
fn gaining_late_const_or_mixin_where_callers_keep_working_is_safe() {
    assert!(modifier_safe(
        "Field",
        &["final"],
        &["final", "late"],
        Field::ModifierAdded
    ));
    assert!(modifier_safe(
        "Constructor",
        &[],
        &["const"],
        Field::ModifierAdded
    ));
    assert!(modifier_safe(
        "Class",
        &[],
        &["mixin"],
        Field::ModifierAdded
    ));
}

#[test]
fn gaining_those_words_on_another_kind_is_not_safe() {
    assert!(!modifier_safe(
        "Method",
        &[],
        &["late"],
        Field::ModifierAdded
    ));
    assert!(!modifier_safe(
        "Method",
        &[],
        &["const"],
        Field::ModifierAdded
    ));
    assert!(!modifier_safe(
        "Enum",
        &[],
        &["mixin"],
        Field::ModifierAdded
    ));
}

#[test]
fn a_factory_constructor_becoming_generative_is_safe_and_losing_const_is_not() {
    assert!(modifier_safe(
        "Constructor",
        &["factory"],
        &[],
        Field::ModifierRemoved
    ));
    assert!(!modifier_safe(
        "Constructor",
        &["const"],
        &[],
        Field::ModifierRemoved
    ));
}

#[test]
fn a_constant_that_became_a_final_variable_is_told_by_the_lost_const_alone() {
    let kind = |words: &[&str]| {
        let old = vec![modified("p.A", "Constant", &["const"])];
        let new = vec![modified("p.A", "Variable", words)];
        judged(old, new, "p.A", Field::Kind)
    };
    assert!(kind(&["final"]));
    assert!(!kind(&["const"]));
    let old = vec![modified("p.A", "Constant", &["const"])];
    let new = vec![modified("p.A", "Variable", &["final"])];
    assert!(judged(old, new, "p.A", Field::ModifierAdded));
}

#[test]
fn a_class_that_became_an_interface_class_is_told_by_the_modifier_alone() {
    let old = vec![modified("p.A", "Class", &[])];
    let new = vec![modified("p.A", "Interface", &["interface"])];
    assert!(judged(old, new, "p.A", Field::Kind));
    let old = vec![modified("p.A", "Class", &[])];
    let new = vec![modified("p.A", "Interface", &[])];
    assert!(!judged(old, new, "p.A", Field::Kind));
}

#[test]
fn an_interface_class_that_became_a_class_is_safe() {
    let pair = || {
        (
            vec![modified("p.A", "Interface", &["interface"])],
            vec![modified("p.A", "Class", &[])],
        )
    };
    let (old, new) = pair();
    assert!(judged(old, new, "p.A", Field::Kind));
    let (old, new) = pair();
    assert!(judged(old, new, "p.A", Field::ModifierRemoved));
}
