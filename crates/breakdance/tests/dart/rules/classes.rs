//! Class rules: becoming abstract or final, and changing into another kind.

use super::*;
use breakdance::ir::rule::Severity;
use breakdance::model::{Kind, Snapshot};

#[test]
fn a_class_that_becomes_abstract_is_became_abstract() {
    let old = snapshot(vec![class("C")]);
    let new = snapshot(vec![with_modifiers(class("C"), &["abstract"])]);
    let findings = run("CLASS_ABSTRACT_ADDED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].facts.code, Code::ModifierAdded);
    assert_eq!(findings[0].facts.modifier.as_deref(), Some("abstract"));
    assert_eq!(findings[0].facts.kind, "class");
    assert_eq!(findings[0].facts.name, "C");
}

#[test]
fn a_class_that_becomes_final_is_became_final() {
    let old = snapshot(vec![class("C")]);
    let new = snapshot(vec![with_modifiers(class("C"), &["final"])]);
    let findings = run("CLASS_FINAL_ADDED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].facts.code, Code::ModifierAdded);
    assert_eq!(findings[0].facts.modifier.as_deref(), Some("final"));
    assert_eq!(findings[0].facts.name, "C");
    assert!(run("CLASS_FINAL_ADDED", &new, &old).is_empty());
}

#[test]
fn a_class_that_becomes_an_enum_is_changed_kind() {
    let old = snapshot(vec![class("C")]);
    let new = snapshot(vec![public(Symbol::new("pkg.C", Kind::Enum, "C"))]);
    let findings = run("OBJECT_KIND_CHANGED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert!(findings[0].message.contains("Enum"));
    assert_eq!(findings[0].facts.code, Code::DeclarationKindChanged);
    assert_eq!(findings[0].facts.name, "C");
    assert_eq!(findings[0].facts.after.as_deref(), Some("Enum"));
    assert_eq!(findings[0].facts.before.as_deref(), Some("Class"));
}

/// The extension `NumTools` that is on `target`, as dartdoc writes its page.
fn extension_on(target: &str) -> Snapshot {
    let body = format!(
        r#"<h1><span class="kind-class">NumTools</span> extension</h1>
<div><dl class="dl-horizontal"><dt>on</dt><dd><ul class="comma-separated clazz-relationships">
<li><a href="https://api.dart.dev/stable/3.13.0/dart-core/{target}-class.html">{target}</a></li>
</ul></dd></dl></div>"#
    );
    let description = "API docs for the NumTools extension from the demo_lib library, for the \
        Dart programming language.";
    crate::common::snap(&[
        crate::common::library(""),
        crate::common::page(description, &body),
    ])
}

const NUM_TOOLS: &str = "package:demo_lib/demo_lib.dart#NumTools";

#[test]
fn an_extension_whose_target_is_narrowed_is_reported() {
    let findings = checked(&extension_on("num"), &extension_on("int"));
    let found = about(&findings, NUM_TOOLS);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].severity, Severity::Breaking);
    assert_eq!(found[0].facts.before.as_deref(), Some("num"));
}

#[test]
fn an_extension_whose_target_is_widened_is_not_reported() {
    let findings = checked(&extension_on("int"), &extension_on("num"));
    assert!(about(&findings, NUM_TOOLS).is_empty());
}

#[test]
fn an_extension_whose_target_does_not_change_is_not_reported() {
    let findings = checked(&extension_on("num"), &extension_on("num"));
    assert!(about(&findings, NUM_TOOLS).is_empty());
}

#[test]
fn an_extension_whose_target_is_replaced_by_an_unrelated_type_is_reported() {
    let findings = checked(&extension_on("num"), &extension_on("String"));
    assert_eq!(about(&findings, NUM_TOOLS).len(), 1);
}

/// A class `B` with the type parameter `T` bound as `bound`, which may be empty.
fn bounded(bound: &[&str]) -> Snapshot {
    let mut class = class("B");
    class.type_params = vec![breakdance::model::TypeParam {
        name: "T".into(),
        bounds: bound
            .iter()
            .map(|b| breakdance::model::TypeRef::text(*b))
            .collect(),
        variance: None,
        default: None,
    }];
    snapshot(vec![class])
}

#[test]
fn a_bound_that_is_loosened_is_not_reported() {
    for (before, after) in [
        (&["num"][..], &["Object"][..]),
        (&["num"], &[]),
        (&["int"], &["num"]),
    ] {
        let findings = checked(&bounded(before), &bounded(after));
        assert!(
            about(&findings, "pkg.B").is_empty(),
            "{before:?} -> {after:?}"
        );
    }
}

#[test]
fn a_bound_that_is_tightened_is_reported() {
    for (before, after) in [
        (&[][..], &["num"][..]),
        (&["Object"], &["num"]),
        (&["num"], &["int"]),
    ] {
        let findings = checked(&bounded(before), &bounded(after));
        assert_eq!(
            about(&findings, "pkg.B").len(),
            1,
            "{before:?} -> {after:?}"
        );
    }
}

#[test]
fn a_class_that_loses_base_is_not_reported() {
    let old = snapshot(vec![with_modifiers(class("C"), &["base"])]);
    let new = snapshot(vec![class("C")]);
    assert!(checked(&old, &new).is_empty());
}

#[test]
fn a_class_that_gains_base_is_reported() {
    let old = snapshot(vec![class("C")]);
    let new = snapshot(vec![with_modifiers(class("C"), &["base"])]);
    let findings = checked(&old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].facts.code, Code::ModifierAdded);
    assert_eq!(findings[0].facts.modifier.as_deref(), Some("base"));
}

#[test]
fn a_class_that_loses_sealed_is_not_told_as_a_lost_base() {
    let old = snapshot(vec![with_modifiers(class("C"), &["base", "sealed"])]);
    let new = snapshot(vec![with_modifiers(class("C"), &["sealed"])]);
    assert!(checked(&old, &new).is_empty());
}
