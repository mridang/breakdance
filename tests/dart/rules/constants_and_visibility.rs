//! Constant and visibility rules: a changed constant value and a public symbol that becomes
//! private.

use super::*;
use super_ast::model::{Kind, Visibility};

#[test]
fn a_public_symbol_that_becomes_private_is_narrowed() {
    let old = snapshot(vec![class("C")]);
    let mut hidden = class("C");
    hidden.visibility = Visibility::Private;
    let new = snapshot(vec![hidden]);
    assert_eq!(run("OBJECT_VISIBILITY_NARROWED", &old, &new).len(), 1);
}

#[test]
fn a_constant_whose_value_changes_is_constant_value_changed() {
    let konst = |v: &str| {
        let mut s = public(Symbol::new("pkg.K", Kind::Constant, "K"));
        s.value = Some(v.into());
        snapshot(vec![s])
    };
    assert_eq!(
        run("CONSTANT_VALUE_CHANGED", &konst("1"), &konst("2")).len(),
        1
    );
    assert!(run("CONSTANT_VALUE_CHANGED", &konst("1"), &konst("1")).is_empty());
}
