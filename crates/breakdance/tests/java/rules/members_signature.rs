//! Checked exceptions added to a public method's throws clause, through the public rule and IR
//! APIs.

use super::builders::*;
use super::support::*;
use breakdance::ir::rule::Severity;
use breakdance::ir::taxonomy::Code;
use breakdance::languages::java::rules::method_throws_added::MethodThrowsAdded;
use breakdance::languages::java::rules::method_throws_removed::MethodThrowsRemoved;
use breakdance::languages::java::rules::return_type_changed::ReturnTypeChanged;
use breakdance::languages::java::rules::return_type_narrowed::ReturnTypeNarrowed;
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

/// The one method `m` of `p.C` with the given result type.
fn returning(ret: &str) -> Snapshot {
    sig_class(vec![with_signature(
        method("p.C#m()", "public", &[]),
        &[],
        Some(ret),
        &[],
    )])
}

#[test]
fn a_result_narrowed_to_a_subtype_the_jdk_table_lists_is_not_reported() {
    for (before, after) in [
        ("java.lang.Number", "java.lang.Integer"),
        (
            "java.util.List<? extends java.lang.Number>",
            "java.util.List<? extends java.lang.Integer>",
        ),
        (
            "java.util.List<java.lang.String>",
            "java.util.ArrayList<java.lang.String>",
        ),
        ("java.lang.CharSequence", "java.lang.String"),
        ("java.lang.Number[]", "java.lang.Integer[]"),
    ] {
        assert!(
            run_all(&returning(before), &returning(after)).is_empty(),
            "{before} to {after}"
        );
    }
}

#[test]
fn a_result_that_widens_or_changes_to_another_known_type_is_still_breaking() {
    for (before, after) in [
        ("java.lang.Integer", "java.lang.Number"),
        ("java.lang.String", "java.lang.Integer"),
        ("int", "long"),
        (
            "java.util.List<java.lang.String>",
            "java.util.List<java.lang.Integer>",
        ),
        (
            "java.util.List<? extends java.lang.Integer>",
            "java.util.List<? extends java.lang.Number>",
        ),
        (
            "java.util.List<java.lang.Number>",
            "java.util.List<java.lang.Integer>",
        ),
        (
            "java.util.List<java.lang.String>",
            "java.util.Set<java.lang.String>",
        ),
    ] {
        assert_eq!(
            run_all(&returning(before), &returning(after)),
            [("RETURN_TYPE_CHANGED".to_string(), "p.C#m()".to_string())],
            "{before} to {after}"
        );
    }
}

#[test]
fn a_result_whose_subtype_relation_the_page_cannot_show_is_left_for_review() {
    let (before, after) = (
        "java.util.concurrent.Future<java.lang.String>",
        "java.util.concurrent.CompletableFuture<java.lang.String>",
    );
    let found = run(&ReturnTypeNarrowed, &returning(before), &returning(after));
    assert_eq!(reported(&found), ["p.C#m()"]);
    assert_eq!(found[0].severity, Severity::Review);
    assert_eq!(
        found[0].message,
        "The method m now returns java.util.concurrent.CompletableFuture<java.lang.String>, not java.util.concurrent.Future<java.lang.String>. If java.util.concurrent.CompletableFuture<java.lang.String> is a subtype of java.util.concurrent.Future<java.lang.String>, only code compiled against the old method fails. Review it."
    );
    assert!(run(&ReturnTypeChanged, &returning(before), &returning(after)).is_empty());
    assert_eq!(
        run_all(&returning(before), &returning(after)),
        [("RETURN_TYPE_NARROWED".to_string(), "p.C#m()".to_string())]
    );
}

#[test]
fn a_result_that_becomes_a_declared_unrelated_type_is_breaking_and_not_reviewed() {
    let found = run_all(&returning("java.lang.String"), &returning("p.Base"));
    assert_eq!(
        found,
        [("RETURN_TYPE_CHANGED".to_string(), "p.C#m()".to_string())]
    );
}

#[test]
fn a_primitive_or_type_variable_result_is_never_left_for_review() {
    for (before, after) in [
        ("int", "java.lang.Foo"),
        ("T", "java.util.concurrent.Future<T>"),
    ] {
        assert!(
            run(&ReturnTypeNarrowed, &returning(before), &returning(after)).is_empty(),
            "{before} to {after}"
        );
    }
}

/// The one method `write` of `p.C` that declares the given exceptions.
fn throwing_write(throws: &[&str]) -> Snapshot {
    snapshot(with_method(throwing("p.C#write()", throws)))
}

#[test]
fn a_thrown_exception_narrowed_to_a_jdk_subclass_is_not_reported() {
    let rows = run_all(
        &throwing_write(&["java.io.IOException"]),
        &throwing_write(&["java.io.FileNotFoundException"]),
    );
    assert!(rows.is_empty(), "{rows:?}");
}

#[test]
fn a_thrown_exception_widened_to_its_jdk_superclass_is_still_reported() {
    let found = run(
        &MethodThrowsAdded,
        &throwing_write(&["java.io.FileNotFoundException"]),
        &throwing_write(&["java.io.IOException"]),
    );
    assert_eq!(reported(&found), ["p.C#write()"]);
    assert_eq!(found[0].facts.after.as_deref(), Some("java.io.IOException"));
}

#[test]
fn a_thrown_exception_replaced_by_an_unrelated_one_is_still_reported() {
    let found = run(
        &MethodThrowsAdded,
        &throwing_write(&["java.io.IOException"]),
        &throwing_write(&["java.lang.InterruptedException"]),
    );
    assert_eq!(reported(&found), ["p.C#write()"]);
}
