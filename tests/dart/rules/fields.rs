//! Field and property rules: type changes, becoming final, and becoming a read-only property.

use super::*;
use super_ast::dart::parser::adapt;
use super_ast::model::Kind;

#[test]
fn a_writable_field_whose_type_changes_is_changed_type_in_both_directions() {
    let field = |t: &str| snapshot(vec![class("C"), member("C", "v", Kind::Field, Some(t))]);
    assert_eq!(
        run("FIELD_CHANGED_TYPE", &field("String"), &field("String?")).len(),
        1
    );
    assert_eq!(
        run("FIELD_CHANGED_TYPE", &field("String?"), &field("String")).len(),
        1
    );
}

#[test]
fn a_getter_only_type_change_that_narrows_is_not_changed_type() {
    let prop = |t: &str| {
        snapshot(vec![
            class("C"),
            with_modifiers(member("C", "v", Kind::Property, Some(t)), &["get"]),
        ])
    };
    assert!(run("FIELD_CHANGED_TYPE", &prop("String?"), &prop("String")).is_empty());
    assert_eq!(
        run("FIELD_CHANGED_TYPE", &prop("String"), &prop("String?")).len(),
        1
    );
}

#[test]
fn a_field_that_gains_final_is_became_final() {
    let old = snapshot(vec![class("C"), member("C", "v", Kind::Field, Some("int"))]);
    let new = snapshot(vec![
        class("C"),
        with_modifiers(member("C", "v", Kind::Field, Some("int")), &["final"]),
    ]);
    assert_eq!(run("FIELD_BECAME_FINAL", &old, &new).len(), 1);
}

#[test]
fn a_writable_field_that_becomes_a_read_only_property_is_breaking() {
    let old = snapshot(vec![
        class("C"),
        member("C", "v", Kind::Field, Some("String")),
    ]);
    let new = snapshot(vec![
        class("C"),
        with_modifiers(member("C", "v", Kind::Property, Some("String")), &["get"]),
    ]);
    let findings = run("FIELD_BECAME_PROPERTY", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "pkg.C.v");
}

#[test]
fn a_writable_field_that_gains_a_getter_and_setter_is_not_a_read_only_property() {
    let old = snapshot(vec![
        class("C"),
        member("C", "v", Kind::Field, Some("bool")),
    ]);
    let new = snapshot(vec![
        class("C"),
        with_modifiers(member("C", "v", Kind::Property, Some("bool")), &["get"]),
        with_modifiers(member("C", "v=", Kind::Property, Some("bool")), &["set"]),
    ]);
    assert!(run("FIELD_BECAME_PROPERTY", &old, &new).is_empty());
}

#[test]
fn a_field_that_becomes_a_getter_and_setter_pair_in_json_is_not_a_read_only_property() {
    let old = adapt(
        r#"{"package":"p","entry":"lib/p.dart","classes":[{"name":"C","exportedAs":"C",
          "fields":[{"name":"debug","type":"bool","nullable":false}]}]}"#,
    )
    .unwrap();
    let new = adapt(
        r#"{"package":"p","entry":"lib/p.dart","classes":[{"name":"C","exportedAs":"C",
          "getters":[{"name":"debug","returnType":"bool","parameters":[]}],
          "setters":[{"name":"debug","returnType":"void","parameters":[{"name":"newValue","type":"bool","kind":"requiredPositional","nullable":false}]}],
          "fields":[{"name":"debug","type":"bool","nullable":false,"synthetic":true}]}]}"#,
    )
    .unwrap();
    assert!(new.symbols.iter().any(|x| x.id == "package:p/p.dart#C.debug="));
    assert!(run("FIELD_BECAME_PROPERTY", &old, &new).is_empty());
}
