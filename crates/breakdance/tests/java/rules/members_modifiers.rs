//! Members that gain or lose the static modifier, and fields that become final.

use super::builders::*;
use super::support::*;
use breakdance::ir::taxonomy::Code;
use breakdance::languages::java::rules::class_static_changed::ClassStaticChanged;
use breakdance::languages::java::rules::field_final_added::FieldFinalAdded;
use breakdance::languages::java::rules::field_static_added::FieldStaticAdded;
use breakdance::languages::java::rules::field_static_removed::FieldStaticRemoved;
use breakdance::languages::java::rules::method_now_abstract::MethodNowAbstract;
use breakdance::languages::java::rules::method_static_added::MethodStaticAdded;
use breakdance::languages::java::rules::method_static_removed::MethodStaticRemoved;

#[test]
fn a_method_that_becomes_abstract_is_reported() {
    let old = snapshot(vec![container("public"), method("p.C#m()", "public", &[])]);
    let new = snapshot(vec![
        container("public"),
        method("p.C#m()", "public", &["abstract"]),
    ]);
    assert_eq!(reported(&run(&MethodNowAbstract, &old, &new)), ["p.C#m()"]);
}

#[test]
fn a_method_that_was_already_abstract_is_not_reported() {
    let old = snapshot(vec![
        container("public"),
        method("p.C#m()", "public", &["abstract"]),
    ]);
    let new = snapshot(vec![
        container("public"),
        method("p.C#m()", "public", &["abstract"]),
    ]);
    assert!(run(&MethodNowAbstract, &old, &new).is_empty());
}

#[test]
fn a_method_that_becomes_static_is_reported() {
    let old = snapshot(vec![container("public"), method("p.C#m()", "public", &[])]);
    let new = snapshot(vec![
        container("public"),
        method("p.C#m()", "public", &["static"]),
    ]);
    assert_eq!(reported(&run(&MethodStaticAdded, &old, &new)), ["p.C#m()"]);
}

#[test]
fn a_static_method_that_stops_being_static_is_reported() {
    let old = snapshot(vec![
        container("public"),
        method("p.C#m()", "public", &["static"]),
    ]);
    let new = snapshot(vec![container("public"), method("p.C#m()", "public", &[])]);
    assert_eq!(
        reported(&run(&MethodStaticRemoved, &old, &new)),
        ["p.C#m()"]
    );
}

#[test]
fn a_field_that_becomes_static_is_reported() {
    let old = snapshot(vec![
        container("public"),
        sym("p.C.f", "field", "public", Some(C), &[]),
    ]);
    let new = snapshot(vec![
        container("public"),
        sym("p.C.f", "field", "public", Some(C), &["static"]),
    ]);
    assert_eq!(reported(&run(&FieldStaticAdded, &old, &new)), ["p.C.f"]);
}

#[test]
fn a_static_field_that_stops_being_static_is_reported() {
    let old = snapshot(vec![
        container("public"),
        sym("p.C.f", "field", "public", Some(C), &["static"]),
    ]);
    let new = snapshot(vec![
        container("public"),
        sym("p.C.f", "field", "public", Some(C), &[]),
    ]);
    assert_eq!(reported(&run(&FieldStaticRemoved, &old, &new)), ["p.C.f"]);
}

#[test]
fn a_field_that_becomes_final_is_reported() {
    let old = snapshot(vec![
        container("public"),
        sym("p.C.f", "field", "public", Some(C), &[]),
    ]);
    let new = snapshot(vec![
        container("public"),
        sym("p.C.f", "field", "public", Some(C), &["final"]),
    ]);
    assert_eq!(reported(&run(&FieldFinalAdded, &old, &new)), ["p.C.f"]);
}

#[test]
fn a_nested_class_that_becomes_static_is_reported() {
    let inner = |mods: &[&str]| sym("p.C.N", "class", "public", Some(C), mods);
    let old = snapshot(vec![container("public"), inner(&[])]);
    let new = snapshot(vec![container("public"), inner(&["static"])]);
    assert_eq!(reported(&run(&ClassStaticChanged, &old, &new)), ["p.C.N"]);
}

#[test]
fn a_nested_class_that_stops_being_static_is_reported() {
    let inner = |mods: &[&str]| sym("p.C.N", "class", "public", Some(C), mods);
    let old = snapshot(vec![container("public"), inner(&["static"])]);
    let new = snapshot(vec![container("public"), inner(&[])]);
    assert_eq!(reported(&run(&ClassStaticChanged, &old, &new)), ["p.C.N"]);
}

#[test]
fn a_nested_class_that_keeps_its_static_modifier_is_not_reported() {
    let inner = || sym("p.C.N", "class", "public", Some(C), &["static"]);
    let old = snapshot(vec![container("public"), inner()]);
    let new = snapshot(vec![container("public"), inner()]);
    assert!(run(&ClassStaticChanged, &old, &new).is_empty());
}

#[test]
fn a_method_that_becomes_abstract_reports_the_modifier() {
    let old = snapshot(vec![container("public"), method("p.C#m()", "public", &[])]);
    let new = snapshot(vec![
        container("public"),
        method("p.C#m()", "public", &["abstract"]),
    ]);
    let found = run(&MethodNowAbstract, &old, &new);
    let facts = &found[0].facts;
    assert_eq!(facts.code, Code::ModifierAdded);
    assert_eq!(facts.modifier.as_deref(), Some("abstract"));
    assert_eq!(facts.kind, "method");
    assert_eq!(facts.name, "m");
    assert_eq!(facts.owner.as_deref(), Some(C));
}

#[test]
fn a_method_that_becomes_static_reports_the_modifier() {
    let old = snapshot(vec![container("public"), method("p.C#m()", "public", &[])]);
    let new = snapshot(vec![
        container("public"),
        method("p.C#m()", "public", &["static"]),
    ]);
    let found = run(&MethodStaticAdded, &old, &new);
    let facts = &found[0].facts;
    assert_eq!(facts.code, Code::ModifierAdded);
    assert_eq!(facts.modifier.as_deref(), Some("static"));
    assert_eq!(facts.name, "m");
}

#[test]
fn a_static_method_that_stops_being_static_reports_the_removed_modifier() {
    let old = snapshot(vec![
        container("public"),
        method("p.C#m()", "public", &["static"]),
    ]);
    let new = snapshot(vec![container("public"), method("p.C#m()", "public", &[])]);
    let found = run(&MethodStaticRemoved, &old, &new);
    let facts = &found[0].facts;
    assert_eq!(facts.code, Code::ModifierRemoved);
    assert_eq!(facts.modifier.as_deref(), Some("static"));
    assert_eq!(facts.name, "m");
}

#[test]
fn a_field_that_becomes_static_reports_the_modifier() {
    let old = snapshot(vec![
        container("public"),
        sym("p.C.f", "field", "public", Some(C), &[]),
    ]);
    let new = snapshot(vec![
        container("public"),
        sym("p.C.f", "field", "public", Some(C), &["static"]),
    ]);
    let found = run(&FieldStaticAdded, &old, &new);
    let facts = &found[0].facts;
    assert_eq!(facts.code, Code::ModifierAdded);
    assert_eq!(facts.modifier.as_deref(), Some("static"));
    assert_eq!(facts.kind, "field");
    assert_eq!(facts.name, "f");
    assert_eq!(facts.owner.as_deref(), Some(C));
}

#[test]
fn a_static_field_that_stops_being_static_reports_the_removed_modifier() {
    let old = snapshot(vec![
        container("public"),
        sym("p.C.f", "field", "public", Some(C), &["static"]),
    ]);
    let new = snapshot(vec![
        container("public"),
        sym("p.C.f", "field", "public", Some(C), &[]),
    ]);
    let found = run(&FieldStaticRemoved, &old, &new);
    let facts = &found[0].facts;
    assert_eq!(facts.code, Code::ModifierRemoved);
    assert_eq!(facts.modifier.as_deref(), Some("static"));
    assert_eq!(facts.name, "f");
}

#[test]
fn a_field_that_becomes_final_reports_the_modifier() {
    let old = snapshot(vec![
        container("public"),
        sym("p.C.f", "field", "public", Some(C), &[]),
    ]);
    let new = snapshot(vec![
        container("public"),
        sym("p.C.f", "field", "public", Some(C), &["final"]),
    ]);
    let found = run(&FieldFinalAdded, &old, &new);
    let facts = &found[0].facts;
    assert_eq!(facts.code, Code::ModifierAdded);
    assert_eq!(facts.modifier.as_deref(), Some("final"));
    assert_eq!(facts.name, "f");
}

#[test]
fn a_nested_class_that_becomes_static_reports_the_added_modifier() {
    let old = snapshot(vec![
        container("public"),
        sym("p.C.N", "class", "public", Some(C), &[]),
    ]);
    let new = snapshot(vec![
        container("public"),
        sym("p.C.N", "class", "public", Some(C), &["static"]),
    ]);
    let found = run(&ClassStaticChanged, &old, &new);
    let facts = &found[0].facts;
    assert_eq!(facts.code, Code::ModifierAdded);
    assert_eq!(facts.modifier.as_deref(), Some("static"));
    assert_eq!(facts.kind, "class");
    assert_eq!(facts.name, "N");
}

#[test]
fn a_nested_class_that_stops_being_static_reports_the_removed_modifier() {
    let old = snapshot(vec![
        container("public"),
        sym("p.C.N", "class", "public", Some(C), &["static"]),
    ]);
    let new = snapshot(vec![
        container("public"),
        sym("p.C.N", "class", "public", Some(C), &[]),
    ]);
    let found = run(&ClassStaticChanged, &old, &new);
    let facts = &found[0].facts;
    assert_eq!(facts.code, Code::ModifierRemoved);
    assert_eq!(facts.modifier.as_deref(), Some("static"));
    assert_eq!(facts.name, "N");
}

#[test]
fn a_static_field_that_becomes_final_is_reported_once() {
    let old = snapshot(vec![
        container("public"),
        sym("p.C#sf", "field", "public", Some(C), &["static"]),
    ]);
    let new = snapshot(vec![
        container("public"),
        with_value(
            sym(
                "p.C#sf",
                "constant",
                "public",
                Some(C),
                &["static", "final"],
            ),
            "0",
        ),
    ]);
    let found = run_all(&old, &new);
    assert_eq!(found, [("API_CHANGED".to_string(), "p.C#sf".to_string())]);
}

#[test]
fn a_constant_that_becomes_a_plain_field_is_still_reported_as_a_kind_change() {
    let old = snapshot(vec![
        container("public"),
        with_value(
            sym(
                "p.C#sf",
                "constant",
                "public",
                Some(C),
                &["static", "final"],
            ),
            "0",
        ),
    ]);
    let new = snapshot(vec![
        container("public"),
        sym("p.C#sf", "field", "public", Some(C), &["static"]),
    ]);
    assert!(!run_all(&old, &new).is_empty());
}

#[test]
fn a_field_that_becomes_volatile_is_not_reported() {
    let field = |mods: &[&str]| {
        snapshot(vec![
            container("public"),
            sym("p.C#f", "field", "public", Some("p.C"), mods),
        ])
    };
    assert!(run_all(&field(&[]), &field(&["volatile"])).is_empty());
    assert!(run_all(&field(&["volatile"]), &field(&[])).is_empty());
}

#[test]
fn a_field_that_gains_other_modifiers_next_to_volatile_is_still_reported() {
    let field = |mods: &[&str]| {
        snapshot(vec![
            container("public"),
            sym("p.C#f", "field", "public", Some("p.C"), mods),
        ])
    };
    for gained in ["final", "static"] {
        let old = field(&["volatile"]);
        let new = field(&["volatile", gained]);
        assert!(!run_all(&old, &new).is_empty(), "{gained}");
    }
    for gained in ["final", "static"] {
        assert!(
            !run_all(&field(&[]), &field(&[gained])).is_empty(),
            "{gained}"
        );
    }
}

#[test]
fn a_method_that_becomes_final_is_still_reported() {
    let old = snapshot(vec![container("public"), method("p.C#m()", "public", &[])]);
    let new = snapshot(vec![
        container("public"),
        method("p.C#m()", "public", &["final"]),
    ]);
    assert!(!run_all(&old, &new).is_empty());
}
