//! Unit tests for `equivalence`, kept beside the code they check.

use super::*;
use crate::ir::rules::core::param::Param;
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use crate::ir::rules::core::shape::Shape;
use crate::ir::rules::core::type_param::TypeParam;
use std::collections::{BTreeMap, BTreeSet};

/// A public function named `f` with the given parameters, written result and type parameters.
fn function(params: &[(&str, &str)], returns: Option<&str>, generics: Vec<TypeParam>) -> Symbol {
    of_kind("function", params, returns, generics)
}

/// A public callable of the given source kind named `f`.
fn of_kind(
    kind: &str,
    params: &[(&str, &str)],
    returns: Option<&str>,
    generics: Vec<TypeParam>,
) -> Symbol {
    let row = SymbolRow {
        id: 1,
        qualified: "pkg.f".into(),
        name: "f".into(),
        kind: None,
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
    let params = params
        .iter()
        .enumerate()
        .map(|(at, (name, ty))| Param::new(at as i64, name.to_string(), Some(ty.to_string())))
        .collect();
    let shape = Shape::new(BTreeSet::new(), Vec::new(), generics, BTreeMap::new());
    Symbol::new(row, Some(returns.map(String::from)), false, params).with_shape(shape)
}

/// A type parameter named `name` with the given bounds.
fn generic(name: &str, bounds: &[&str]) -> TypeParam {
    TypeParam::new(name.into(), bounds.iter().map(|b| b.to_string()).collect())
}

/// A plain text that is identical on both sides is the same written type.
#[test]
fn identical_text_is_the_same_type() {
    let old = function(&[], Some("u8"), vec![]);
    assert!(same_written(&old, &old, "u8", "u8"));
}

/// A type parameter renamed in place is the same type, the parameter's uses renamed with it.
#[test]
fn a_renamed_type_parameter_is_the_same_type() {
    let old = function(&[("t", "T")], Some("(T, T)"), vec![generic("T", &[])]);
    let new = function(&[("t", "X")], Some("(X, X)"), vec![generic("X", &[])]);
    assert!(same_written(&old, &new, "T", "X"));
    assert!(same_written(&old, &new, "(T, T)", "(X, X)"));
}

/// Two different types stay different even after a rename.
#[test]
fn a_different_type_is_not_the_same_after_a_rename() {
    let old = function(&[("t", "T")], None, vec![generic("T", &[])]);
    let new = function(&[("t", "X")], None, vec![generic("X", &[])]);
    assert!(!same_written(&old, &new, "T", "u8"));
}

/// A reference whose lifetime is named but elided to the same meaning is the same type.
#[test]
fn an_explicit_lifetime_equal_to_elision_is_the_same_type() {
    let old = function(&[("s", "&str")], Some("&str"), vec![]);
    let new = function(
        &[("s", "&'a str")],
        Some("&'a str"),
        vec![generic("'a", &[])],
    );
    assert!(same_written(&old, &new, "&str", "&'a str"));
    assert!(same_written(&old, &new, "&str", "&str"));
}

/// An explicit lifetime is not the same as elision when the function takes two references, since
/// elision could give the output a different lifetime.
#[test]
fn an_explicit_lifetime_with_two_references_is_not_the_same() {
    let old = function(&[("s", "&str"), ("t", "&str")], Some("&str"), vec![]);
    let new = function(
        &[("s", "&'a str"), ("t", "&str")],
        Some("&'a str"),
        vec![generic("'a", &[])],
    );
    assert!(!same_written(&old, &new, "&str", "&'a str"));
}

/// A method's elided output lifetime comes from `&self`, so the explicit form is not the same.
#[test]
fn an_explicit_lifetime_on_a_method_is_not_the_same() {
    let old = of_kind("method", &[("s", "&str")], Some("&str"), vec![]);
    let new = function(
        &[("s", "&'a str")],
        Some("&'a str"),
        vec![generic("'a", &[])],
    );
    assert!(!same_written(&old, &new, "&str", "&'a str"));
}

/// An `impl Trait` argument made a named type parameter with the same bounds is the same type.
#[test]
fn an_impl_argument_named_with_the_same_bounds_is_the_same_type() {
    let old = function(&[("items", "impl IntoIterator<Item = u32>")], None, vec![]);
    let new = function(
        &[("items", "I")],
        None,
        vec![generic("I", &["IntoIterator<Item = u32>"])],
    );
    assert!(same_written(
        &old,
        &new,
        "impl IntoIterator<Item = u32>",
        "I"
    ));
}

/// A named type parameter that is given other bounds is a different type.
#[test]
fn an_impl_argument_named_with_other_bounds_is_not_the_same() {
    let old = function(&[("items", "impl IntoIterator<Item = u32>")], None, vec![]);
    let new = function(
        &[("items", "I")],
        None,
        vec![generic("I", &["IntoIterator<Item = u64>"])],
    );
    assert!(!same_written(
        &old,
        &new,
        "impl IntoIterator<Item = u32>",
        "I"
    ));
}

/// A named type becoming an `impl Trait` argument is not the same, since callers could name it.
#[test]
fn a_named_argument_made_an_impl_argument_is_not_the_same() {
    let old = function(
        &[("items", "I")],
        None,
        vec![generic("I", &["IntoIterator<Item = u32>"])],
    );
    let new = function(&[("items", "impl IntoIterator<Item = u32>")], None, vec![]);
    assert!(!same_written(
        &old,
        &new,
        "I",
        "impl IntoIterator<Item = u32>"
    ));
}
