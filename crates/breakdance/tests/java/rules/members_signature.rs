//! Checked exceptions added to a public method's throws clause, through the public rule and IR
//! APIs.

use super::builders::*;
use super::support::*;
use breakdance::ir::rule::Severity;
use breakdance::ir::taxonomy::Code;
use breakdance::languages::java::rules::method_throws_added::MethodThrowsAdded;
use breakdance::languages::java::rules::method_throws_removed::MethodThrowsRemoved;
use breakdance::model::Snapshot;
use serde_json::json;

/// A public method of `C` that declares the given exception types.
fn throwing(id: &str, throws: &[&str]) -> serde_json::Value {
    let throws: Vec<serde_json::Value> = throws.iter().map(|t| ty_json(t)).collect();
    let signature = json!({"params": [], "returns": null, "throws": throws});
    let fields = method(id, "public", &[]);
    let object = fields
        .as_object()
        .into_iter()
        .flatten()
        .map(|(key, value)| (key.clone(), value.clone()));
    serde_json::Value::Object(
        object
            .chain([("signature".to_string(), signature)])
            .collect(),
    )
}

/// The container and the one method, as the snapshot's symbols.
fn with_method(method: serde_json::Value) -> Vec<serde_json::Value> {
    vec![container("public"), method]
}

#[test]
fn a_checked_exception_added_to_a_public_method_is_reported_on_the_method() {
    let old = snapshot(with_method(throwing("p.C#write()", &[])));
    let new = snapshot(with_method(throwing(
        "p.C#write()",
        &["java.io.IOException"],
    )));
    let found = run(&MethodThrowsAdded, &old, &new);
    assert_eq!(reported(&found), ["p.C#write()"]);
    assert_eq!(found[0].severity, Severity::Breaking);
}

#[test]
fn an_unchecked_exception_added_to_a_public_method_is_not_reported() {
    let old = snapshot(with_method(throwing("p.C#write()", &[])));
    let new = snapshot(with_method(throwing(
        "p.C#write()",
        &["java.lang.IllegalStateException"],
    )));
    assert!(run(&MethodThrowsAdded, &old, &new).is_empty());
}

#[test]
fn a_method_whose_throws_clause_is_unchanged_is_not_reported() {
    let old = snapshot(with_method(throwing(
        "p.C#write()",
        &["java.io.IOException"],
    )));
    let new = snapshot(with_method(throwing(
        "p.C#write()",
        &["java.io.IOException"],
    )));
    assert!(run(&MethodThrowsAdded, &old, &new).is_empty());
}

#[test]
fn a_subtype_of_a_declared_checked_exception_is_not_reported() {
    let app = sym("p.AppException", "class", "public", None, &[]);
    let disk = with_supers(
        sym("p.DiskException", "class", "public", None, &[]),
        "extends",
        &["p.AppException"],
    );
    let old = snapshot(vec![
        container("public"),
        app.clone(),
        throwing("p.C#write()", &["p.AppException"]),
    ]);
    let new = snapshot(vec![
        container("public"),
        app,
        disk,
        throwing("p.C#write()", &["p.DiskException"]),
    ]);
    assert!(run(&MethodThrowsAdded, &old, &new).is_empty());
}

#[test]
fn a_checked_exception_removed_from_a_public_method_is_reported_on_the_method() {
    let old = snapshot(with_method(throwing(
        "p.C#write()",
        &["java.io.IOException"],
    )));
    let new = snapshot(with_method(throwing("p.C#write()", &[])));
    let found = run(&MethodThrowsRemoved, &old, &new);
    assert_eq!(reported(&found), ["p.C#write()"]);
    assert_eq!(found[0].severity, Severity::Breaking);
}

#[test]
fn a_throws_clause_unchanged_is_not_reported_as_removed() {
    let old = snapshot(with_method(throwing(
        "p.C#write()",
        &["java.io.IOException"],
    )));
    let new = snapshot(with_method(throwing(
        "p.C#write()",
        &["java.io.IOException"],
    )));
    assert!(run(&MethodThrowsRemoved, &old, &new).is_empty());
}

#[test]
fn an_unchecked_exception_removed_from_a_public_method_is_not_reported() {
    let old = snapshot(with_method(throwing(
        "p.C#write()",
        &["java.lang.IllegalStateException"],
    )));
    let new = snapshot(with_method(throwing("p.C#write()", &[])));
    assert!(run(&MethodThrowsRemoved, &old, &new).is_empty());
}

#[test]
fn a_checked_exception_narrowed_to_a_subtype_is_not_reported() {
    let old = snapshot(with_method(throwing(
        "p.C#write()",
        &["java.io.IOException"],
    )));
    let new = snapshot(with_method(throwing(
        "p.C#write()",
        &["java.io.FileNotFoundException"],
    )));
    assert!(run(&MethodThrowsRemoved, &old, &new).is_empty());
}

#[test]
fn a_checked_exception_added_reports_the_exception() {
    let old = snapshot(with_method(throwing("p.C#write()", &[])));
    let new = snapshot(with_method(throwing(
        "p.C#write()",
        &["java.io.IOException"],
    )));
    let found = run(&MethodThrowsAdded, &old, &new);
    let facts = &found[0].facts;
    assert_eq!(facts.code, Code::ErrorAdded);
    assert_eq!(facts.after.as_deref(), Some("java.io.IOException"));
    assert_eq!(facts.kind, "method");
    assert_eq!(facts.name, "write");
}

#[test]
fn a_checked_exception_removed_reports_the_exception() {
    let old = snapshot(with_method(throwing(
        "p.C#write()",
        &["java.io.IOException"],
    )));
    let new = snapshot(with_method(throwing("p.C#write()", &[])));
    let found = run(&MethodThrowsRemoved, &old, &new);
    let facts = &found[0].facts;
    assert_eq!(facts.code, Code::ErrorRemoved);
    assert_eq!(facts.before.as_deref(), Some("java.io.IOException"));
    assert_eq!(facts.kind, "method");
    assert_eq!(facts.name, "write");
}

fn sig_class(members: Vec<serde_json::Value>) -> Snapshot {
    let mut out = vec![
        container("public"),
        with_supers(class("p.Sub", "public", &[]), "extends", &["p.Base"]),
        class("p.Base", "public", &[]),
    ];
    out.extend(members);
    snapshot(out)
}

fn rows(old: &Snapshot, new: &Snapshot) -> Vec<String> {
    run_all(old, new).into_iter().map(|(_, s)| s).collect()
}

#[test]
fn a_constructor_that_gains_a_checked_exception_is_reported() {
    let ctor = |throws: &[&str]| {
        let id = "p.C#C()";
        let c = sym(id, "constructor", "public", Some(C), &[]);
        sig_class(vec![with_signature(c, &[], None, throws)])
    };
    let found = run(
        &MethodThrowsAdded,
        &ctor(&[]),
        &ctor(&["java.io.IOException"]),
    );
    assert_eq!(reported(&found), ["p.C#C()"]);
}

#[test]
fn a_constructor_that_drops_a_checked_exception_is_reported() {
    let ctor = |throws: &[&str]| {
        let c = sym("p.C#C()", "constructor", "public", Some(C), &[]);
        sig_class(vec![with_signature(c, &[], None, throws)])
    };
    let found = run(
        &MethodThrowsRemoved,
        &ctor(&["java.io.IOException"]),
        &ctor(&[]),
    );
    assert_eq!(reported(&found), ["p.C#C()"]);
}

#[test]
fn a_result_that_narrows_to_a_declared_subtype_is_not_reported() {
    let m = |ret: &str| {
        sig_class(vec![with_signature(
            method("p.C#m()", "public", &[]),
            &[],
            Some(ret),
            &[],
        )])
    };
    assert!(rows(&m("p.Base"), &m("p.Sub")).is_empty());
}

#[test]
fn a_result_that_changes_to_an_unrelated_type_is_reported() {
    let m = |ret: &str| {
        sig_class(vec![with_signature(
            method("p.C#m()", "public", &[]),
            &[],
            Some(ret),
            &[],
        )])
    };
    assert_eq!(rows(&m("p.Sub"), &m("p.Base")), ["p.C#m()"]);
}

#[test]
fn a_void_method_that_returns_a_value_is_not_reported() {
    let m = |ret: &str| {
        sig_class(vec![with_signature(
            method("p.C#m()", "public", &[]),
            &[],
            Some(ret),
            &[],
        )])
    };
    assert!(rows(&m("void"), &m("int")).is_empty());
}

#[test]
fn a_parameter_that_widens_is_not_reported_as_removed() {
    let m = |ty: &str| {
        let id = format!("p.C#m({ty})");
        let mut member = method(&id, "public", &[]);
        member["name"] = json!("m");
        sig_class(vec![with_signature(member, &[ty], Some("void"), &[])])
    };
    for (before, after) in [
        ("int", "long"),
        ("java.lang.String", "java.lang.Object"),
        ("p.Sub", "p.Base"),
    ] {
        assert!(
            rows(&m(before), &m(after)).is_empty(),
            "{before} to {after}"
        );
    }
}

#[test]
fn a_parameter_that_narrows_is_reported_as_removed() {
    let m = |ty: &str| {
        let id = format!("p.C#m({ty})");
        let mut member = method(&id, "public", &[]);
        member["name"] = json!("m");
        sig_class(vec![with_signature(member, &[ty], Some("void"), &[])])
    };
    for (before, after) in [("long", "int"), ("java.lang.Object", "java.lang.String")] {
        assert_eq!(
            rows(&m(before), &m(after)),
            [format!("p.C#m({before})")],
            "{before} to {after}"
        );
    }
}
