//! Unit tests for the Java coverage of the complete comparison, kept beside the code they check.

use super::*;
use crate::ir::rules::core::change::SymbolPair;
use crate::ir::rules::core::field::{Field, FieldChange};
use crate::ir::rules::core::param::Param;
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use crate::ir::rules::core::shape::Shape;
use crate::ir::rules::core::side::Side;
use crate::ir::rules::core::type_param::TypeParam;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// A symbol with a qualified name, an optional parent and a visibility word.
fn symbol(qualified: &str, parent: Option<&str>, visibility: &str) -> Symbol {
    with_kind(qualified, parent, visibility, "method", None, Vec::new())
}

/// A symbol of the given source kind, with its value and its parameters.
fn with_kind(
    qualified: &str,
    parent: Option<&str>,
    visibility: &str,
    source_kind: &str,
    value: Option<&str>,
    params: Vec<Param>,
) -> Symbol {
    let scip = match source_kind {
        "constant" => "Constant",
        "field" => "Field",
        _ => "Method",
    };
    let row = SymbolRow {
        id: 1,
        qualified: qualified.into(),
        name: qualified
            .rsplit(['.', '#'])
            .next()
            .unwrap_or(qualified)
            .into(),
        kind: Some(scip.into()),
        source_kind: source_kind.into(),
        visibility: Some(visibility.into()),
        internal: false,
        deprecated: false,
        parent_id: None,
        parent_name: parent.map(String::from),
        value: value.map(String::from),
        type_text: None,
        file: None,
        line: None,
    };
    Symbol::new(row, Some(None), false, params).with_shape(Shape::default())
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

/// A symbol with a shape: the `(relation, name)` supertypes it writes, and the modifier words.
fn shaped(qualified: &str, extends: &[(&str, &str)], modifiers: &[&str]) -> Symbol {
    let relations: Vec<(String, String)> = extends
        .iter()
        .map(|(relation, name)| (relation.to_string(), name.to_string()))
        .collect();
    let names: BTreeSet<String> = extends.iter().map(|(_, name)| name.to_string()).collect();
    let mods: BTreeSet<String> = modifiers.iter().map(|word| word.to_string()).collect();
    let shape =
        Shape::new(mods, relations, Vec::new(), BTreeMap::new()).with_supertype_names(names);
    symbol(qualified, None, "public").with_shape(shape)
}

/// Whether the safe-in check accepts the one field of the given kind that differs for the symbol
/// `name`, between its old and new versions in the change of `old` and `new`. The field must
/// differ, or the check panics.
fn judged(old: Vec<Symbol>, new: Vec<Symbol>, name: &str, field: Field) -> bool {
    let change = Change::of(side(old), side(new));
    let before = change.base().get(name).expect("old symbol");
    let after = change.head().get(name).expect("new symbol");
    let found = FieldChange::between(before, after)
        .into_iter()
        .find(|change| *change.field() == field)
        .expect("the field differs");
    let pair = SymbolPair {
        old: before,
        new: after,
    };
    Java::safe_in(&found, pair, &change)
}

#[test]
fn a_removed_supertype_the_new_side_still_reaches_is_safe() {
    let old = vec![shaped("p.Child", &[("implements", "p.Base")], &[])];
    let new = vec![
        shaped("p.Child", &[("extends", "p.Mid")], &[]),
        shaped("p.Mid", &[("implements", "p.Base")], &[]),
    ];
    assert!(judged(old, new, "p.Child", Field::SupertypeRemoved));
}

#[test]
fn a_removed_supertype_the_new_side_does_not_reach_is_breaking() {
    let old = vec![shaped("p.Child", &[("implements", "p.Base")], &[])];
    let new = vec![shaped("p.Child", &[], &[])];
    assert!(!judged(old, new, "p.Child", Field::SupertypeRemoved));
}

#[test]
fn a_field_that_becomes_transient_is_safe() {
    let old = vec![shaped("p.C#f", &[], &[])];
    let new = vec![shaped("p.C#f", &[], &["transient"])];
    assert!(judged(old, new, "p.C#f", Field::ModifierAdded));
}

#[test]
fn a_field_that_stops_being_transient_is_safe() {
    let old = vec![shaped("p.C#f", &[], &["transient"])];
    let new = vec![shaped("p.C#f", &[], &[])];
    assert!(judged(old, new, "p.C#f", Field::ModifierRemoved));
}

#[test]
fn a_field_that_becomes_volatile_is_safe() {
    let old = vec![shaped("p.C#f", &[], &[])];
    let new = vec![shaped("p.C#f", &[], &["volatile"])];
    assert!(judged(old, new, "p.C#f", Field::ModifierAdded));
}

#[test]
fn a_field_that_stops_being_volatile_is_safe() {
    let old = vec![shaped("p.C#f", &[], &["volatile"])];
    let new = vec![shaped("p.C#f", &[], &[])];
    assert!(judged(old, new, "p.C#f", Field::ModifierRemoved));
}

#[test]
fn a_field_that_becomes_final_is_still_breaking() {
    let old = vec![shaped("p.C#f", &[], &[])];
    let new = vec![shaped("p.C#f", &[], &["final"])];
    assert!(!judged(old, new, "p.C#f", Field::ModifierAdded));
}

#[test]
fn a_field_that_becomes_static_is_still_breaking() {
    let old = vec![shaped("p.C#f", &[], &[])];
    let new = vec![shaped("p.C#f", &[], &["static"])];
    assert!(!judged(old, new, "p.C#f", Field::ModifierAdded));
}

/// A public symbol that declares the named type parameters, each with its bounds.
fn generic(qualified: &str, params: &[(&str, &[&str])]) -> Symbol {
    let type_params: Vec<TypeParam> = params
        .iter()
        .map(|(name, bounds)| {
            TypeParam::new(
                name.to_string(),
                bounds.iter().map(|bound| bound.to_string()).collect(),
            )
        })
        .collect();
    let shape = Shape::new(BTreeSet::new(), Vec::new(), type_params, BTreeMap::new());
    symbol(qualified, None, "public").with_shape(shape)
}

#[test]
fn a_type_parameter_added_to_a_non_generic_type_is_safe() {
    let old = vec![generic("p.C", &[])];
    let new = vec![generic("p.C", &[("T", &[])])];
    assert!(judged(old, new, "p.C", Field::TypeParams));
}

#[test]
fn a_type_parameter_bound_added_to_an_existing_one_is_still_breaking() {
    let old = vec![generic("p.C", &[("T", &[])])];
    let new = vec![generic("p.C", &[("T", &["java.lang.Number"])])];
    assert!(!judged(old, new, "p.C", Field::TypeParams));
}

#[test]
fn a_type_parameter_removed_from_a_generic_type_is_still_breaking() {
    let old = vec![generic("p.C", &[("T", &[])])];
    let new = vec![generic("p.C", &[])];
    assert!(!judged(old, new, "p.C", Field::TypeParams));
}

/// A public method with the given parameters and modifier words.
fn method_with(qualified: &str, params: Vec<Param>, modifiers: &[&str]) -> Symbol {
    let mods: BTreeSet<String> = modifiers.iter().map(|word| word.to_string()).collect();
    let shape = Shape::new(mods, Vec::new(), Vec::new(), BTreeMap::new());
    with_kind(qualified, None, "public", "method", None, params).with_shape(shape)
}

/// The one parameter of a method, at position 0, of the given written type and passing kind.
fn param(kind: &str, ty: &str) -> Vec<Param> {
    let passed = Param::new(0, "parts".into(), Some(ty.into()));
    vec![passed.with_passing(kind == "variadic", kind.into(), None)]
}

#[test]
fn an_abstract_method_that_becomes_default_is_safe() {
    let old = vec![method_with("p.I#m()", Vec::new(), &["abstract"])];
    let new = vec![method_with("p.I#m()", Vec::new(), &["default"])];
    assert!(judged(old, new, "p.I#m()", Field::ModifierAdded));
}

#[test]
fn a_static_method_that_becomes_default_is_still_breaking() {
    let old = vec![method_with("p.I#m()", Vec::new(), &["static"])];
    let new = vec![method_with("p.I#m()", Vec::new(), &["default"])];
    assert!(!judged(old, new, "p.I#m()", Field::ModifierAdded));
}

#[test]
fn an_array_parameter_that_becomes_varargs_of_the_same_type_is_safe() {
    let old = vec![method_with(
        "p.C#join(java.lang.String[])",
        param("positional", "java.lang.String[]"),
        &[],
    )];
    let new = vec![method_with(
        "p.C#join(java.lang.String[])",
        param("variadic", "java.lang.String[]"),
        &[],
    )];
    let name = "p.C#join(java.lang.String[])";
    assert!(judged(old, new, name, Field::ParamPassing(0)));
}

#[test]
fn a_varargs_parameter_that_becomes_an_array_is_still_breaking() {
    let old = vec![method_with(
        "p.C#join(java.lang.String[])",
        param("variadic", "java.lang.String[]"),
        &[],
    )];
    let new = vec![method_with(
        "p.C#join(java.lang.String[])",
        param("positional", "java.lang.String[]"),
        &[],
    )];
    let name = "p.C#join(java.lang.String[])";
    assert!(!judged(old, new, name, Field::ParamPassing(0)));
}

#[test]
fn a_value_of_an_instance_field_that_changes_is_safe() {
    let old = vec![with_kind(
        "p.C#f",
        None,
        "public",
        "field",
        Some("\"a\""),
        Vec::new(),
    )];
    let new = vec![with_kind(
        "p.C#f",
        None,
        "public",
        "field",
        None,
        Vec::new(),
    )];
    assert!(judged(old, new, "p.C#f", Field::Value));
}

#[test]
fn a_value_of_a_constant_that_changes_is_still_breaking() {
    let old = vec![with_kind(
        "p.C.K",
        None,
        "public",
        "constant",
        Some("1"),
        Vec::new(),
    )];
    let new = vec![with_kind(
        "p.C.K",
        None,
        "public",
        "constant",
        Some("2"),
        Vec::new(),
    )];
    assert!(!judged(old, new, "p.C.K", Field::Value));
}

#[test]
fn a_bound_loosened_to_a_super_wildcard_is_safe() {
    let old = vec![generic("p.C", &[("T", &["java.lang.Comparable<T>"])])];
    let new = vec![generic(
        "p.C",
        &[("T", &["java.lang.Comparable<? super T>"])],
    )];
    assert!(judged(old, new, "p.C", Field::TypeParams));
}

#[test]
fn a_bound_tightened_to_a_super_wildcard_is_still_breaking() {
    let old = vec![generic(
        "p.C",
        &[("T", &["java.lang.Comparable<? super T>"])],
    )];
    let new = vec![generic("p.C", &[("T", &["java.lang.Comparable<T>"])])];
    assert!(!judged(old, new, "p.C", Field::TypeParams));
}

/// The name and the old and new versions of a method whose one parameter changes type.
fn retyped(before: &str, after: &str) -> (&'static str, Vec<Symbol>, Vec<Symbol>) {
    let name = "p.C#take(java.util.List)";
    let old = vec![method_with(name, param("positional", before), &[])];
    let new = vec![method_with(name, param("positional", after), &[])];
    (name, old, new)
}

#[test]
fn a_parameter_widened_to_an_extends_wildcard_is_safe() {
    let (name, old, new) = retyped(
        "java.util.List<java.lang.String>",
        "java.util.List<? extends java.lang.CharSequence>",
    );
    assert!(judged(old, new, name, Field::ParamType(0)));
}

#[test]
fn a_parameter_narrowed_from_an_extends_wildcard_is_still_breaking() {
    let (name, old, new) = retyped(
        "java.util.List<? extends java.lang.CharSequence>",
        "java.util.List<java.lang.String>",
    );
    assert!(!judged(old, new, name, Field::ParamType(0)));
}

#[test]
fn a_parameter_changed_to_an_unrelated_argument_is_still_breaking() {
    let (name, old, new) = retyped(
        "java.util.List<java.lang.String>",
        "java.util.List<java.lang.Integer>",
    );
    assert!(!judged(old, new, name, Field::ParamType(0)));
}

fn member_of(owner: &str, qualified: &str, modifiers: &[&str]) -> Symbol {
    let mods: BTreeSet<String> = modifiers.iter().map(|word| word.to_string()).collect();
    let shape = Shape::new(mods, Vec::new(), Vec::new(), BTreeMap::new());
    with_kind(qualified, Some(owner), "public", "method", None, Vec::new()).with_shape(shape)
}

#[test]
fn a_method_that_becomes_final_in_a_final_class_is_safe() {
    let old = vec![
        shaped("p.C", &[], &["final"]),
        member_of("p.C", "p.C#run()", &[]),
    ];
    let new = vec![
        shaped("p.C", &[], &["final"]),
        member_of("p.C", "p.C#run()", &["final"]),
    ];
    assert!(judged(old, new, "p.C#run()", Field::ModifierAdded));
}

#[test]
fn a_method_that_becomes_final_in_an_open_class_is_still_breaking() {
    let old = vec![shaped("p.C", &[], &[]), member_of("p.C", "p.C#run()", &[])];
    let new = vec![
        shaped("p.C", &[], &[]),
        member_of("p.C", "p.C#run()", &["final"]),
    ];
    assert!(!judged(old, new, "p.C#run()", Field::ModifierAdded));
}

#[test]
fn an_unbounded_wildcard_respelled_as_extends_object_is_safe() {
    let (name, old, new) = retyped(
        "java.util.List<?>",
        "java.util.List<? extends java.lang.Object>",
    );
    assert!(judged(old, new, name, Field::ParamType(0)));
}

#[test]
fn an_unbounded_wildcard_narrowed_to_another_bound_is_still_breaking() {
    let (name, old, new) = retyped(
        "java.util.List<?>",
        "java.util.List<? extends java.lang.CharSequence>",
    );
    assert!(!judged(old, new, name, Field::ParamType(0)));
}
