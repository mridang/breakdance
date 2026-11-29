//! Constant and property values: how they are compared.

use super::*;

/// '1' and 1 are different values, as in the old rule.
#[test]
fn a_constant_value_is_compared_as_written() {
    assert_eq!(
        messages(
            "CONSTANT_VALUE_CHANGED",
            vec![valued(member("A", "X", Kind::Constant, Vis::Public), "1")],
            vec![valued(member("A", "X", Kind::Constant, Vis::Public), "1")],
        ),
        vec![]
    );
}

#[test]
fn a_private_constant_value_is_not_checked() {
    let old = vec![valued(member("A", "X", Kind::Constant, Vis::Private), "1")];
    let new = vec![valued(member("A", "X", Kind::Constant, Vis::Private), "2")];
    assert!(run("CONSTANT_VALUE_CHANGED", old, new).is_empty());
}

#[test]
fn an_untyped_property_with_no_default_equals_a_null_default() {
    let old = vec![member("A", "p", Kind::Property, Vis::Public)];
    let new = vec![valued(
        member("A", "p", Kind::Property, Vis::Public),
        "null",
    )];
    assert!(run("PROPERTY_DEFAULT_CHANGED", old, new).is_empty());
}
