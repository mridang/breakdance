//! Kind and type rules: variables becoming constants, changed types and alias-to-defined changes.

use super::*;

#[test]
fn a_variable_that_becomes_a_constant_is_flagged() {
    let old = make_snapshot(vec![make_variable("example.com/lib.V", "int")]);
    let mut konst = make_symbol("example.com/lib.V", Kind::Constant, Some("example.com/lib"));
    konst.ty = Some(ty("int"));
    let new = make_snapshot(vec![konst]);
    let findings = run("OBJECT_KIND_CHANGED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "public example.com/lib.V changed kind: variable -> constant"
    );
}

#[test]
fn a_variable_whose_type_changes_is_flagged() {
    let old = make_snapshot(vec![make_variable("example.com/lib.V", "int")]);
    let new = make_snapshot(vec![make_variable("example.com/lib.V", "string")]);
    let findings = run("MEMBER_TYPE_CHANGED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "public example.com/lib.V changed type: int -> string"
    );
}

#[test]
fn a_function_whose_signature_is_the_same_text_is_not_a_type_change() {
    let old = make_snapshot(vec![make_function(
        "example.com/lib.F",
        &[("a", "int")],
        None,
    )]);
    let new = make_snapshot(vec![make_function(
        "example.com/lib.F",
        &[("a", "int")],
        None,
    )]);
    assert!(run("MEMBER_TYPE_CHANGED", &old, &new).is_empty());
}

#[test]
fn an_alias_that_becomes_a_defined_type_is_flagged_even_with_the_same_type() {
    let old = make_snapshot(vec![make_type_alias("example.com/lib.U", "alias", "int")]);
    let new = make_snapshot(vec![make_type_alias("example.com/lib.U", "defined", "int")]);
    let findings = run("MEMBER_TYPE_CHANGED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "public example.com/lib.U changed type: alias of int -> defined type int"
    );
}

#[test]
fn an_alias_that_stays_an_alias_is_not_a_type_change() {
    let old = make_snapshot(vec![make_type_alias("example.com/lib.U", "alias", "int")]);
    let new = make_snapshot(vec![make_type_alias("example.com/lib.U", "alias", "int")]);
    assert!(run("MEMBER_TYPE_CHANGED", &old, &new).is_empty());
}
