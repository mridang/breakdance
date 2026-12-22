//! Unit tests for `types`, kept beside the private code they check.

use super::*;
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use crate::ir::rules::core::shape::Shape;
use crate::ir::rules::core::type_param::TypeParam;
use std::collections::BTreeMap;

/// A public function with the generic parameters `generics` (name and bound) and parameters of the
/// types `params`, returning `returns`.
fn function(generics: &[(&str, &str)], params: &[&str], returns: Option<&str>) -> Symbol {
    let row = SymbolRow {
        id: 1,
        qualified: "Lib.f(_:)".into(),
        name: "f".into(),
        kind: Some("Function".into()),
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
        .zip(0..)
        .map(|(ty, at)| {
            crate::ir::rules::core::param::Param::new(at, format!("p{at}"), Some(ty.to_string()))
        })
        .collect();
    let type_params = generics
        .iter()
        .map(|(name, bound)| {
            let bounds = if bound.is_empty() {
                vec![]
            } else {
                vec![bound.to_string()]
            };
            TypeParam::new(name.to_string(), bounds)
        })
        .collect();
    let shape = Shape::new(Default::default(), vec![], type_params, BTreeMap::new());
    Symbol::new(row, Some(returns.map(String::from)), false, params).with_shape(shape)
}

fn renames(pairs: &[(&str, &str)]) -> Renames {
    Renames(
        pairs
            .iter()
            .map(|(now, was)| (now.to_string(), was.to_string()))
            .collect(),
        Default::default(),
    )
}

#[test]
fn a_renamed_generic_parameter_is_spelled_as_it_was() {
    let renames = renames(&[("Value", "T")]);
    assert_eq!(renames.old_spelling("[Value]"), "[T]");
    assert_eq!(
        renames.old_spelling("Dictionary<String, Value>"),
        "Dictionary<String, T>"
    );
    assert_eq!(renames.old_spelling("ValueBox"), "ValueBox");
    assert_eq!(renames.old_spelling("Outer.Value"), "Outer.Value");
    assert!(renames.same("[T]", "[Value]"));
    assert!(!renames.same("[T]", "[Item]"));
}

#[test]
fn swapped_generic_parameters_are_renamed_at_once() {
    let renames = renames(&[("B", "A"), ("A", "B")]);
    assert_eq!(renames.old_spelling("(A, B)"), "(B, A)");
}

#[test]
fn a_closure_that_drops_escaping_is_compatible_and_one_that_gains_it_is_not() {
    let none = Renames(vec![], Default::default());
    let symbol = function(&[], &["() -> Void"], None);
    let shift = |old, new| super::shift(&none, old, new, &symbol, 0);
    assert_eq!(
        shift("@escaping () -> Void", "() -> Void"),
        Some(Shift::Compatible)
    );
    assert_eq!(
        shift("() -> Void", "@escaping () -> Void"),
        Some(Shift::EscapingAdded)
    );
    assert_eq!(shift("@escaping () -> Void", "(Int) -> Void"), None);
}

#[test]
fn an_optional_widens_and_a_dropped_optional_does_not() {
    let none = Renames(vec![], Default::default());
    let symbol = function(&[], &["Int?"], None);
    assert_eq!(
        shift(&none, "Int", "Int?", &symbol, 0),
        Some(Shift::Widened)
    );
    assert_eq!(shift(&none, "Int?", "Int", &symbol, 0), None);
    assert_eq!(shift(&none, "Int", "String?", &symbol, 0), None);
}

#[test]
fn an_array_widens_only_to_a_collection_of_the_same_element() {
    let none = Renames(vec![], Default::default());
    let symbol = function(&[], &["some Sequence<Int>"], None);
    let shift = |old, new| super::shift(&none, old, new, &symbol, 0);
    assert_eq!(shift("[Int]", "some Sequence<Int>"), Some(Shift::Widened));
    assert_eq!(shift("[Int]", "any Collection<Int>"), Some(Shift::Widened));
    assert_eq!(shift("[Int]", "some Sequence<String>"), None);
    assert_eq!(shift("[Int]", "Sequence<Int>"), None);
    assert_eq!(shift("[Int: String]", "some Sequence<Int>"), None);
}

#[test]
fn an_existential_widens_to_a_generic_used_once_with_that_bound() {
    let none = Renames(vec![], Default::default());
    let bounded = function(&[("S", "Shape")], &["S"], None);
    assert_eq!(
        shift(&none, "any Shape", "S", &bounded, 0),
        Some(Shift::Widened)
    );
    assert_eq!(
        shift(&none, "Shape", "S", &bounded, 0),
        Some(Shift::Widened)
    );
    let other = function(&[("S", "Other")], &["S"], None);
    assert_eq!(shift(&none, "any Shape", "S", &other, 0), None);
    let shared = function(&[("S", "Shape")], &["S", "S"], None);
    assert_eq!(shift(&none, "any Shape", "S", &shared, 0), None);
    let returned = function(&[("S", "Shape")], &["S"], Some("S"));
    assert_eq!(shift(&none, "any Shape", "S", &returned, 0), None);
}

#[test]
fn a_protocol_refines_the_ones_it_inherits_from_and_not_the_reverse() {
    assert!(refines("Hashable", "Equatable"));
    assert!(refines("Swift.Comparable", "Swift.Equatable"));
    assert!(refines("Codable", "Decodable"));
    assert!(!refines("Equatable", "Hashable"));
    assert!(!refines("Hashable", "Comparable"));
    assert!(!refines("Hashable", "Hashable"));
}
