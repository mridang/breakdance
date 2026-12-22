//! Unit tests for `generic_parameters_changed`, kept beside the code they check.

use super::*;
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use crate::ir::rules::core::shape::Shape;
use crate::ir::rules::core::type_param::TypeParam;
use std::collections::{BTreeMap, BTreeSet};

/// A public trait named `Store` declaring the given parameters. Each entry is `T`, `T = u8`,
/// `const N: usize` or `const N: usize = 1`; a leading quote makes a lifetime.
fn trait_with(params: &[&str]) -> Symbol {
    let row = SymbolRow {
        id: 1,
        qualified: "pkg.Store".into(),
        name: "Store".into(),
        kind: None,
        source_kind: "trait".into(),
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
    let type_params: Vec<TypeParam> = params.iter().map(|text| parsed(text)).collect();
    let consts: BTreeMap<String, String> = params
        .iter()
        .filter(|text| text.starts_with("const "))
        .map(|text| {
            let name = named(text);
            let ty = text
                .split_once(':')
                .map(|(_, t)| t.split('=').next().unwrap_or("").trim().to_string())
                .unwrap_or_default();
            (name, ty)
        })
        .collect();
    let attributes = if consts.is_empty() {
        BTreeMap::new()
    } else {
        BTreeMap::from([(
            "ext.const_params".to_string(),
            serde_json::to_string(&consts).unwrap_or_default(),
        )])
    };
    let shape = Shape::new(BTreeSet::new(), Vec::new(), type_params, attributes);
    Symbol::new(row, None, false, Vec::new()).with_shape(shape)
}

/// The name of a parameter written as in `trait_with`.
fn named(text: &str) -> String {
    let rest = text.trim_start_matches("const ");
    rest.split([':', '='])
        .next()
        .unwrap_or(rest)
        .trim()
        .to_string()
}

/// A type parameter read from its written form, with its default when it has one.
fn parsed(text: &str) -> TypeParam {
    let rest = text.trim_start_matches("const ");
    let name = named(text);
    let default = rest.split_once('=').map(|(_, d)| d.trim().to_string());
    TypeParam::new(name, Vec::new()).with_default(default)
}

/// Whether the parameters of the old trait break against the parameters of the new one.
fn breaks(old: &[&str], new: &[&str]) -> bool {
    Generics::breaks(
        &Generics::of(&trait_with(old)),
        &Generics::of(&trait_with(new)),
    )
}

/// A required parameter added to the end breaks every implementer that names the old count.
#[test]
fn a_required_parameter_added_at_the_end_breaks() {
    assert!(breaks(&["T"], &["T", "U"]));
}

/// A parameter with a default added at the end does not break existing uses.
#[test]
fn a_defaulted_parameter_added_at_the_end_is_safe() {
    assert!(!breaks(&["T"], &["T", "U = u8"]));
}

/// A default that is taken away makes a parameter required, which breaks.
#[test]
fn a_default_that_becomes_required_breaks() {
    assert!(breaks(&["A", "B = i64"], &["A", "B"]));
}

/// A default added to a parameter that had none is not a break.
#[test]
fn a_default_added_to_a_parameter_is_safe() {
    assert!(!breaks(&["T"], &["T = u8"]));
}

/// A removed parameter breaks uses that name it.
#[test]
fn a_removed_parameter_breaks() {
    assert!(breaks(&["T", "U"], &["T"]));
}

/// A parameter renamed at the same position does not change how the type is used.
#[test]
fn a_renamed_parameter_is_safe() {
    assert!(!breaks(&["T"], &["U"]));
}

/// The same parameters in another order change which type each position stands for.
#[test]
fn swapped_type_parameters_break() {
    assert!(breaks(&["T", "U"], &["U", "T"]));
}

/// A type parameter and a const parameter that swap places break, since their kinds differ.
#[test]
fn a_const_and_a_type_that_swap_places_break() {
    assert!(breaks(&["const N: usize", "T"], &["T", "const N: usize"]));
}

/// A type parameter that becomes a const parameter at the same position breaks.
#[test]
fn a_type_parameter_that_becomes_a_const_breaks() {
    assert!(breaks(&["T"], &["const T: usize"]));
}

/// A const parameter that changes its type at the same position breaks uses that write a value of
/// the old type.
#[test]
fn a_const_parameter_that_changes_its_type_breaks() {
    assert!(breaks(&["const N: usize"], &["const N: u8"]));
}

/// A const parameter that keeps its type, even under another name, is safe.
#[test]
fn a_const_parameter_that_keeps_its_type_is_safe() {
    assert!(!breaks(&["const N: usize"], &["const M: usize"]));
}

/// Lifetimes are left to TYPE_LIFETIME_PARAMS_CHANGED, so adding one here changes nothing.
#[test]
fn a_lifetime_is_not_read_here() {
    assert!(!breaks(&["T"], &["'a", "T"]));
}

/// The written form lists the parameters in position order, with const parameters marked.
#[test]
fn the_written_form_lists_each_parameter() {
    let generics = Generics::of(&trait_with(&["const N: usize", "T"]));
    assert_eq!(generics.written(), "const N: usize, T");
}
