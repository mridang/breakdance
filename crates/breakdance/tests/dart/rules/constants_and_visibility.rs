//! Constant and visibility rules: a changed constant value and a public symbol that becomes
//! private.

use super::*;
use breakdance::model::{Kind, Visibility};

#[test]
fn a_public_symbol_that_becomes_private_is_narrowed() {
    let old = snapshot(vec![class("C")]);
    let mut hidden = class("C");
    hidden.visibility = Visibility::Private;
    let new = snapshot(vec![hidden]);
    let findings = run("OBJECT_VISIBILITY_NARROWED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].facts.code, Code::AccessReduced);
    assert_eq!(findings[0].facts.name, "C");
    assert_eq!(findings[0].facts.before.as_deref(), Some("public"));
    assert_eq!(findings[0].facts.after.as_deref(), Some("private"));
}

#[test]
fn a_constant_whose_value_changes_is_constant_value_changed() {
    let konst = |v: &str| {
        let mut s = public(Symbol::new("pkg.K", Kind::Constant, "K"));
        s.value = Some(v.into());
        snapshot(vec![s])
    };
    let findings = run("CONSTANT_VALUE_CHANGED", &konst("1"), &konst("2"));
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].facts.code, Code::ValueChanged);
    assert_eq!(findings[0].facts.kind, "constant");
    assert_eq!(findings[0].facts.name, "K");
    assert_eq!(findings[0].facts.before.as_deref(), Some("1"));
    assert_eq!(findings[0].facts.after.as_deref(), Some("2"));
    assert!(run("CONSTANT_VALUE_CHANGED", &konst("1"), &konst("1")).is_empty());
}

#[test]
fn a_public_symbol_that_gains_internal_is_internal_marked() {
    let old = snapshot(vec![class("C")]);
    let mut marked = class("C");
    marked.internal = true;
    let new = snapshot(vec![marked]);
    let findings = run("INTERNAL_MARKED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].facts.code, Code::AccessReduced);
    assert_eq!(findings[0].facts.name, "C");
    assert_eq!(findings[0].facts.before.as_deref(), Some("public"));
    assert_eq!(findings[0].facts.after.as_deref(), Some("internal"));
    assert!(run("INTERNAL_MARKED", &new, &new).is_empty());
    assert!(run("INTERNAL_MARKED", &new, &old).is_empty());
}

#[test]
fn an_enum_value_whose_constructor_arguments_change_is_enum_constant_arguments_changed() {
    let value = |call: &str| {
        let mut case = public(Symbol::new("pkg.Level.low", Kind::EnumCase, "low"));
        case.parent = Some("pkg.Level".into());
        case.value = Some(call.into());
        snapshot(vec![case])
    };
    let findings = run(
        "ENUM_CONSTANT_ARGUMENTS_CHANGED",
        &value("Level(1)"),
        &value("Level(2)"),
    );
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "pkg.Level.low");
    assert_eq!(findings[0].facts.code, Code::ValueChanged);
    assert_eq!(findings[0].facts.name, "low");
    assert_eq!(findings[0].facts.owner.as_deref(), Some("pkg.Level"));
    assert_eq!(findings[0].facts.before.as_deref(), Some("Level(1)"));
    assert_eq!(findings[0].facts.after.as_deref(), Some("Level(2)"));
    assert!(
        run(
            "ENUM_CONSTANT_ARGUMENTS_CHANGED",
            &value("Level(1)"),
            &value("Level(1)")
        )
        .is_empty()
    );
}
