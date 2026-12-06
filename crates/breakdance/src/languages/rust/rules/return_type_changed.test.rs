//! Unit tests for `return_type_changed`, kept beside the code they check.

use super::*;
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use crate::ir::rules::core::shape::Shape;

/// A function or method named `run` with the given written return type and modifiers.
fn callable(kind: &str, returns: Option<&str>, modifiers: &[&str]) -> Symbol {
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

/// A callable with no written return type yields the unit type.
#[test]
fn a_callable_without_a_written_return_type_yields_unit() {
    let symbol = callable("function", None, &[]);
    assert_eq!(Yielded::of(&symbol).text(), "()");
}

/// An async callable's text is its written value, and its future wraps that value.
#[test]
fn an_async_callable_is_a_future_of_its_written_value() {
    let symbol = callable("function", Some("u8"), &["async"]);
    assert_eq!(Yielded::of(&symbol).text(), "u8");
    assert_eq!(
        Yielded::of(&symbol).future().as_deref(),
        Some("impl Future<Output = u8>")
    );
}

/// An async unit callable is the same future as a non-async one that returns `impl Future<Output =
/// ()>`, so the two compare equal across asyncness.
#[test]
fn an_async_unit_callable_equals_a_future_returning_one() {
    let old = callable("function", Some("impl Future<Output = ()>"), &[]);
    let new = callable("function", None, &["async"]);
    assert_eq!(Yielded::of(&old).future(), Yielded::of(&new).future(),);
}

/// A bare `impl Future` does not write its output, so it has no future to compare.
#[test]
fn a_bare_impl_future_has_no_future_to_compare() {
    let symbol = callable("function", Some("impl Future"), &[]);
    assert_eq!(Yielded::of(&symbol).future(), None);
}

/// A method that gains a written return value changes its result from unit to that value.
#[test]
fn a_method_that_gains_a_return_value_changes_its_result() {
    let old = callable("method", None, &[]);
    let new = callable("method", Some("u8"), &[]);
    let (before, after) = (Yielded::of(&old).text(), Yielded::of(&new).text());
    let found = Transition::between(None, Some(&before), Some(&after));
    assert_eq!(
        found.map(|t| t.describe()),
        Some("from () to u8".to_string())
    );
}

/// An opaque `impl Iterator` result that becomes a concrete type is not compared: callers can only
/// use the result through the trait, which the concrete type keeps.
#[test]
fn an_opaque_result_that_becomes_concrete_is_not_compared() {
    let old = callable("function", Some("impl Iterator<Item = u16>"), &[]);
    let new = callable("function", Some("Range<u16>"), &[]);
    assert!(ReturnTypeChanged::compared(&old, &new).is_none());
}

/// A concrete result that becomes opaque is still compared, since callers could name the old type.
#[test]
fn a_concrete_result_that_becomes_opaque_is_compared() {
    let old = callable("function", Some("Range<u16>"), &[]);
    let new = callable("function", Some("impl Iterator<Item = u16>"), &[]);
    assert!(ReturnTypeChanged::compared(&old, &new).is_some());
}

/// A boxed trait object that gains `Send` is a strengthening, so it is not compared.
#[test]
fn a_result_that_gains_an_auto_trait_is_not_compared() {
    let old = callable("function", Some("Box<dyn Speak>"), &[]);
    let new = callable("function", Some("Box<dyn Speak + Send>"), &[]);
    assert!(ReturnTypeChanged::compared(&old, &new).is_none());
}

/// A boxed trait object that loses `Send` is breaking, so it is still compared.
#[test]
fn a_result_that_loses_an_auto_trait_is_compared() {
    let old = callable("function", Some("Box<dyn Speak + Send>"), &[]);
    let new = callable("function", Some("Box<dyn Speak>"), &[]);
    assert!(ReturnTypeChanged::compared(&old, &new).is_some());
}
