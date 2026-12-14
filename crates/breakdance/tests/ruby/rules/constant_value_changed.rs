//! The Ruby constant rule tests: a public constant whose value changes.

use super::fixtures::*;

#[test]
fn a_public_constant_changing_its_value_is_a_finding() {
    let constant = |value: &str| {
        let mut c = Symbol::new("Client::MAX", Kind::Constant, "MAX");
        c.parent = Some("Client".into());
        c.visibility = ModelVisibility::Public;
        c.value = Some(value.into());
        c
    };
    let old = snapshot(vec![constant("1")]);
    let new = snapshot(vec![constant("2")]);
    let found = run("CONSTANT_VALUE_CHANGED", &old, &new);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].rule, "CONSTANT_VALUE_CHANGED");
    let fact = &found[0].facts;
    assert_eq!(fact.code, Code::ValueChanged);
    assert_eq!(
        (fact.kind.as_str(), fact.name.as_str()),
        ("constant", "MAX")
    );
    assert_eq!(fact.owner.as_deref(), Some("Client"));
    assert_eq!(fact.before.as_deref(), Some("1"));
    assert_eq!(fact.after.as_deref(), Some("2"));
}
