//! Unit tests for `type_params`, kept beside the code they check.

use super::*;
use crate::ir::rules::core::param::Param;
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use crate::ir::rules::core::shape::Shape;
use crate::ir::rules::core::type_param::TypeParam;
use std::collections::{BTreeMap, BTreeSet};

/// A public function named `f` with the given parameters and type parameters.
fn function(params: &[(&str, &str)], generics: Vec<TypeParam>) -> Symbol {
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
    let params = params
        .iter()
        .enumerate()
        .map(|(at, (name, ty))| Param::new(at as i64, name.to_string(), Some(ty.to_string())))
        .collect();
    let shape = Shape::new(BTreeSet::new(), Vec::new(), generics, BTreeMap::new());
    Symbol::new(row, Some(None), false, params).with_shape(shape)
}

/// A type parameter named `name` with the given bounds and default.
fn generic(name: &str, bounds: &[&str], default: Option<&str>) -> TypeParam {
    TypeParam::new(name.into(), bounds.iter().map(|b| b.to_string()).collect())
        .with_default(default.map(String::from))
}

/// Dropping a bound is looser, so callers that met the old bound still compile.
#[test]
fn dropping_a_bound_is_loosened() {
    let old = function(&[], vec![generic("T", &["Clone"], None)]);
    let new = function(&[], vec![generic("T", &[], None)]);
    assert!(loosened(&old, &new));
}

/// Adding a bound makes callers that passed the old types fail to compile.
#[test]
fn adding_a_bound_is_not_loosened() {
    let old = function(&[], vec![generic("T", &[], None)]);
    let new = function(&[], vec![generic("T", &["Debug"], None)]);
    assert!(!loosened(&old, &new));
}

/// A defaulted type parameter added at the end leaves every written use valid.
#[test]
fn a_defaulted_parameter_added_at_the_end_is_loosened() {
    let old = function(&[], vec![generic("A", &[], None)]);
    let new = function(
        &[],
        vec![generic("A", &[], None), generic("B", &[], Some("u8"))],
    );
    assert!(loosened(&old, &new));
}

/// A required type parameter added makes every written use stop compiling.
#[test]
fn a_required_parameter_added_is_not_loosened() {
    let old = function(&[], vec![generic("A", &[], None)]);
    let new = function(&[], vec![generic("A", &[], None), generic("B", &[], None)]);
    assert!(!loosened(&old, &new));
}

/// A default added to an existing parameter is looser.
#[test]
fn a_default_added_to_an_existing_parameter_is_loosened() {
    let old = function(&[], vec![generic("T", &[], None)]);
    let new = function(&[], vec![generic("T", &[], Some("u32"))]);
    assert!(loosened(&old, &new));
}

/// A default that is removed, or changed, changes what the bare name means.
#[test]
fn a_default_removed_or_changed_is_not_loosened() {
    let with_u8 = function(&[], vec![generic("T", &[], Some("u8"))]);
    let bare = function(&[], vec![generic("T", &[], None)]);
    let with_u16 = function(&[], vec![generic("T", &[], Some("u16"))]);
    assert!(!loosened(&with_u8, &bare));
    assert!(!loosened(&with_u8, &with_u16));
}

/// A parameter renamed in place keeps its position and its bounds.
#[test]
fn a_parameter_renamed_in_place_is_loosened() {
    let old = function(&[], vec![generic("T", &[], None)]);
    let new = function(&[], vec![generic("X", &[], None)]);
    assert!(loosened(&old, &new));
}

/// Two parameters that swap places are a reorder, which changes what each turbofish position means.
#[test]
fn parameters_that_swap_places_are_not_loosened() {
    let old = function(&[], vec![generic("T", &[], None), generic("U", &[], None)]);
    let new = function(&[], vec![generic("U", &[], None), generic("T", &[], None)]);
    assert!(!loosened(&old, &new));
}

/// A lifetime parameter that appears only through elision is not a change in meaning.
#[test]
fn a_lifetime_added_where_elision_gave_the_same_is_loosened() {
    let old = function(&[("s", "&str")], vec![]);
    let new = function(&[("s", "&'a str")], vec![generic("'a", &[], None)]);
    assert!(loosened(&old, &new));
}

/// An `impl Trait` argument named as a type parameter with the same bounds adds a type parameter
/// that every caller can leave to inference.
#[test]
fn an_impl_argument_named_with_the_same_bounds_is_added_for_impl_args() {
    let old = function(&[("items", "impl IntoIterator<Item = u32>")], vec![]);
    let new = function(
        &[("items", "I")],
        vec![generic("I", &["IntoIterator<Item = u32>"], None)],
    );
    assert!(added_for_impl_args(&old, &new));
    assert!(!loosened(&old, &new));
}

/// A new type parameter that no argument uses is not inferred by callers, so it is breaking.
#[test]
fn an_unused_added_parameter_is_not_added_for_impl_args() {
    let old = function(&[("items", "impl IntoIterator<Item = u32>")], vec![]);
    let new = function(
        &[("items", "u8")],
        vec![generic("I", &["IntoIterator<Item = u32>"], None)],
    );
    assert!(!added_for_impl_args(&old, &new));
}

/// A lifetime that no written parameter, result or bound names any more can be dropped.
#[test]
fn a_dropped_lifetime_that_is_no_longer_named_is_dropped_unused() {
    let old = function(&[], vec![generic("'a", &[], None)]);
    let new = function(&[], vec![]);
    assert!(lifetimes_dropped(&old, &new));
}

/// A lifetime that the new parameters still name is not dropped unused.
#[test]
fn a_dropped_lifetime_that_is_still_named_is_not_dropped_unused() {
    let old = function(&[("s", "&'a str")], vec![generic("'a", &[], None)]);
    let new = function(&[("s", "&'a str")], vec![]);
    assert!(!lifetimes_dropped(&old, &new));
}

/// A lifetime dropped together with a required type parameter added is still a change.
#[test]
fn a_dropped_lifetime_with_a_required_type_parameter_added_is_not_dropped_unused() {
    let old = function(&[], vec![generic("'a", &[], None)]);
    let new = function(&[], vec![generic("T", &[], None)]);
    assert!(!lifetimes_dropped(&old, &new));
}

/// A lifetime that is added, or that stays, is not a dropped one.
#[test]
fn a_lifetime_that_is_added_is_not_dropped() {
    let old = function(&[], vec![]);
    let new = function(&[], vec![generic("'a", &[], None)]);
    assert!(!lifetimes_dropped(&old, &new));
    assert!(!lifetimes_dropped(&new, &new));
}

/// Relaxing the implicit `Sized` bound with `?Sized` accepts every type the old one did.
#[test]
fn relaxing_the_sized_bound_is_loosened() {
    let old = function(&[], vec![generic("T", &[], None)]);
    let new = function(&[], vec![generic("T", &["?Sized"], None)]);
    assert!(loosened(&old, &new));
}

/// Dropping `?Sized` requires `Sized` again, so callers that passed an unsized type fail.
#[test]
fn restoring_the_sized_bound_is_not_loosened() {
    let old = function(&[], vec![generic("T", &["?Sized"], None)]);
    let new = function(&[], vec![generic("T", &[], None)]);
    assert!(!loosened(&old, &new));
}

/// A real bound added next to `?Sized` still narrows what callers may pass.
#[test]
fn a_bound_added_beside_unsized_is_not_loosened() {
    let old = function(&[], vec![generic("T", &[], None)]);
    let new = function(&[], vec![generic("T", &["?Sized", "Debug"], None)]);
    assert!(!loosened(&old, &new));
}
