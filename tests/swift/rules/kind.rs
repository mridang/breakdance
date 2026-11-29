//! Breaking-change rule tests for the Swift adapter, one rule family per file.

use super::snapshots::*;
use super_ast::model::*;

#[test]
fn changing_a_property_to_a_field_gives_one_kind_change() {
    let old = base();
    let mut new = old.clone();
    sym(&mut new, "DemoLib.Response.status").kind = Kind::Field;
    let findings = run("OBJECT_CHANGED_KIND", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "public DemoLib.Response.status changed kind from Property to Field"
    );
}

#[test]
fn a_variable_becoming_a_constant_is_not_a_kind_change() {
    let mut old = base();
    sym(&mut old, "DemoLib.Response.status").kind = Kind::Variable;
    let mut new = old.clone();
    sym(&mut new, "DemoLib.Response.status").kind = Kind::Constant;
    assert!(run("OBJECT_CHANGED_KIND", &old, &new).is_empty());
}
