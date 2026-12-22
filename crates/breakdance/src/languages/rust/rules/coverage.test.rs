//! Unit tests for the Rust coverage of the complete comparison, kept beside the code they check.

use super::*;
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use crate::ir::rules::core::shape::Shape;
use crate::ir::rules::core::side::Side;
use crate::ir::rules::core::symbol::Symbol;
use std::collections::{HashMap, HashSet};

/// A public function named `run` with the given written result and modifiers.
fn callable(returns: Option<&str>, modifiers: &[&str]) -> Symbol {
    let row = SymbolRow {
        id: 1,
        qualified: "pkg.run".into(),
        name: "run".into(),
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
    let shape = Shape::new(
        modifiers.iter().map(|m| m.to_string()).collect(),
        Default::default(),
        Vec::new(),
        Default::default(),
    );
    Symbol::new(row, Some(returns.map(String::from)), false, Vec::new()).with_shape(shape)
}

/// A side holding the symbols; every symbol here is public.
fn side(symbols: Vec<Symbol>) -> Side {
    let public: HashSet<String> = symbols.iter().map(|s| s.qualified().to_string()).collect();
    Side::new(symbols, public, HashMap::new())
}

/// Whether every field that differs for `run` between the two versions is safe.
fn all_safe(old: Symbol, new: Symbol) -> bool {
    let change = Change::of(side(vec![old]), side(vec![new]));
    let before = change.base().get("pkg.run").expect("old symbol");
    let after = change.head().get("pkg.run").expect("new symbol");
    let pair = SymbolPair {
        old: before,
        new: after,
    };
    FieldChange::between(before, after)
        .iter()
        .all(|field| Rust::safe(field, pair))
}

/// A bare `impl Future` that becomes an async unit callable has nothing to compare, so the change
/// is safe, as RETURN_TYPE_CHANGED leaves it.
#[test]
fn a_bare_impl_future_that_becomes_an_async_unit_callable_is_safe() {
    let old = callable(Some("impl Future"), &[]);
    let new = callable(None, &["async"]);
    assert!(all_safe(old, new));
}

/// An async callable and the non-async one that returns the same future are the same result.
#[test]
fn an_async_callable_and_the_future_it_returns_are_safe() {
    let old = callable(Some("impl Future<Output = u8>"), &[]);
    let new = callable(Some("u8"), &["async"]);
    assert!(all_safe(old, new));
}

/// An async callable that yields a different value than the future it replaces is still breaking.
#[test]
fn an_async_callable_that_yields_another_value_is_breaking() {
    let old = callable(Some("impl Future<Output = u8>"), &[]);
    let new = callable(Some("u16"), &["async"]);
    assert!(!all_safe(old, new));
}

/// A result that changes between two written types is still breaking.
#[test]
fn a_written_result_that_changes_type_is_breaking() {
    let old = callable(Some("u8"), &[]);
    let new = callable(Some("u16"), &[]);
    assert!(!all_safe(old, new));
}

/// A bare `impl Future` that becomes a written value, with neither side async, is still breaking,
/// because the rule compares the written results there.
#[test]
fn a_bare_impl_future_that_becomes_a_written_value_is_breaking() {
    let old = callable(Some("impl Future"), &[]);
    let new = callable(Some("u8"), &[]);
    assert!(!all_safe(old, new));
}

/// A public function named `run` with the given parameters, written result, modifiers and type
/// parameters.
fn shaped(
    params: &[(&str, &str)],
    returns: Option<&str>,
    modifiers: &[&str],
    generics: Vec<crate::ir::rules::core::type_param::TypeParam>,
) -> Symbol {
    let row = SymbolRow {
        id: 1,
        qualified: "pkg.run".into(),
        name: "run".into(),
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
    let params = params
        .iter()
        .enumerate()
        .map(|(at, (name, ty))| {
            crate::ir::rules::core::param::Param::new(
                at as i64,
                name.to_string(),
                Some(ty.to_string()),
            )
        })
        .collect();
    let shape = Shape::new(
        modifiers.iter().map(|m| m.to_string()).collect(),
        Default::default(),
        generics,
        Default::default(),
    );
    Symbol::new(row, Some(returns.map(String::from)), false, params).with_shape(shape)
}

/// A type parameter named `name` with the given bounds.
fn bounded(name: &str, bounds: &[&str]) -> crate::ir::rules::core::type_param::TypeParam {
    crate::ir::rules::core::type_param::TypeParam::new(
        name.into(),
        bounds.iter().map(|b| b.to_string()).collect(),
    )
}

/// A function that becomes `const fn` is safe: callers that called it at run time still compile.
#[test]
fn a_function_that_becomes_const_is_safe() {
    let old = callable(Some("u8"), &[]);
    let new = callable(Some("u8"), &["const"]);
    assert!(all_safe(old, new));
}

/// A `const fn` that stops being const breaks callers that use it in a constant.
#[test]
fn a_const_function_that_stops_being_const_is_breaking() {
    let old = callable(Some("u8"), &["const"]);
    let new = callable(Some("u8"), &[]);
    assert!(!all_safe(old, new));
}

/// A bound dropped from a type parameter is safe.
#[test]
fn a_bound_dropped_from_a_type_parameter_is_safe() {
    let old = shaped(
        &[("t", "T")],
        Some("T"),
        &[],
        vec![bounded("T", &["Clone"])],
    );
    let new = shaped(&[("t", "T")], Some("T"), &[], vec![bounded("T", &[])]);
    assert!(all_safe(old, new));
}

/// A bound added to a type parameter is breaking.
#[test]
fn a_bound_added_to_a_type_parameter_is_breaking() {
    let old = shaped(&[("t", "T")], Some("T"), &[], vec![bounded("T", &[])]);
    let new = shaped(
        &[("t", "T")],
        Some("T"),
        &[],
        vec![bounded("T", &["Debug"])],
    );
    assert!(!all_safe(old, new));
}

/// A type parameter renamed in place, with its uses renamed too, is safe.
#[test]
fn a_type_parameter_renamed_in_place_is_safe() {
    let old = shaped(&[("t", "T")], Some("(T, T)"), &[], vec![bounded("T", &[])]);
    let new = shaped(&[("t", "X")], Some("(X, X)"), &[], vec![bounded("X", &[])]);
    assert!(all_safe(old, new));
}

/// An `impl Trait` argument named as a type parameter with the same bounds is safe.
#[test]
fn an_impl_argument_named_with_the_same_bounds_is_safe() {
    let old = shaped(
        &[("items", "impl IntoIterator<Item = u32>")],
        None,
        &[],
        vec![],
    );
    let new = shaped(
        &[("items", "I")],
        None,
        &[],
        vec![bounded("I", &["IntoIterator<Item = u32>"])],
    );
    assert!(all_safe(old, new));
}

/// An explicit lifetime on a plain function, where elision gave the same meaning, is safe.
#[test]
fn an_explicit_lifetime_equal_to_elision_is_safe() {
    let old = shaped(&[("s", "&str")], Some("&str"), &[], vec![]);
    let new = shaped(
        &[("s", "&'a str")],
        Some("&'a str"),
        &[],
        vec![bounded("'a", &[])],
    );
    assert!(all_safe(old, new));
}

/// A trait method that gains a default body keeps every implementor working, so it is safe.
#[test]
fn a_default_added_to_a_method_is_safe() {
    let old = callable(None, &[]);
    let new = callable(None, &["default"]);
    assert!(all_safe(old, new));
}

/// A trait method that loses its default body breaks implementors that relied on it.
#[test]
fn a_default_removed_from_a_method_is_breaking() {
    let old = callable(None, &["default"]);
    let new = callable(None, &[]);
    assert!(!all_safe(old, new));
}

/// A type that stops being `non_exhaustive` only lets more code compile, so it is safe.
#[test]
fn non_exhaustive_removed_is_safe() {
    let old = callable(None, &["non_exhaustive"]);
    let new = callable(None, &[]);
    assert!(all_safe(old, new));
}

/// A type that becomes `non_exhaustive` stops outside code from building it, so it is breaking.
#[test]
fn non_exhaustive_added_is_breaking() {
    let old = callable(None, &[]);
    let new = callable(None, &["non_exhaustive"]);
    assert!(!all_safe(old, new));
}

/// A public item named `run` of the given source kind, with a recorded value and modifiers.
fn item(kind: &str, value: Option<&str>, modifiers: &[&str]) -> Symbol {
    let row = SymbolRow {
        id: 1,
        qualified: "pkg.run".into(),
        name: "run".into(),
        kind: None,
        source_kind: kind.into(),
        visibility: Some("public".into()),
        internal: false,
        deprecated: false,
        parent_id: None,
        parent_name: None,
        value: value.map(String::from),
        type_text: None,
        file: None,
        line: None,
    };
    let shape = Shape::new(
        modifiers.iter().map(|m| m.to_string()).collect(),
        Default::default(),
        Vec::new(),
        Default::default(),
    );
    Symbol::new(row, None, false, Vec::new()).with_shape(shape)
}

/// The fields of `run` that differ between the two versions and are not safe, in words.
fn unsafe_fields(old: Symbol, new: Symbol) -> Vec<String> {
    let change = Change::of(side(vec![old]), side(vec![new]));
    let before = change.base().get("pkg.run").expect("old symbol");
    let after = change.head().get("pkg.run").expect("new symbol");
    let pair = SymbolPair {
        old: before,
        new: after,
    };
    FieldChange::between(before, after)
        .iter()
        .filter(|field| !Rust::safe(field, pair))
        .map(|field| field.describe())
        .collect()
}

/// A const that becomes a static is one change of kind: the `static` word and the value that
/// rustdoc does not show for a static say the same thing again.
#[test]
fn a_const_that_becomes_a_static_leaves_only_its_kind_change() {
    let old = item("constant", Some("1"), &[]);
    let new = item("variable", None, &["static"]);
    assert_eq!(unsafe_fields(old, new).len(), 1);
}

/// A static that becomes a const is one change of kind too.
#[test]
fn a_static_that_becomes_a_const_leaves_only_its_kind_change() {
    let old = item("variable", None, &["static"]);
    let new = item("constant", Some("1"), &[]);
    assert_eq!(unsafe_fields(old, new).len(), 1);
}

/// A constant of the same kind that changes its value, or a static that gains `mut`, is still
/// reported.
#[test]
fn a_value_or_modifier_change_without_a_kind_change_is_not_safe() {
    let value = unsafe_fields(
        item("constant", Some("1"), &[]),
        item("constant", Some("2"), &[]),
    );
    assert_eq!(value.len(), 1);
    let konst = unsafe_fields(
        item("variable", None, &["static"]),
        item("variable", None, &["static", "mut"]),
    );
    assert_eq!(konst.len(), 1);
}
