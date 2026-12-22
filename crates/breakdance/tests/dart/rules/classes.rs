//! Class rules: becoming abstract or final, and changing into another kind.

use super::*;
use breakdance::ir::rule::Severity;
use breakdance::model::{Kind, Snapshot, Symbol};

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

#[test]
fn a_mixin_that_gains_an_on_constraint_is_reported() {
    let old = snapshot(vec![mixin("M", &[]), class("Parent")]);
    let new = snapshot(vec![mixin("M", &["Parent"]), class("Parent")]);
    let findings = run("MIXIN_CONSTRAINT_ADDED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].severity, Severity::Breaking);
    assert_eq!(findings[0].symbol, "pkg.M");
    assert_eq!(findings[0].facts.code, Code::ParentAdded);
    assert_eq!(findings[0].facts.after.as_deref(), Some("Parent"));
    assert_eq!(
        findings[0].message,
        "The mixin M now requires Parent of every class that applies it. A class that does not extend or implement Parent fails."
    );
}

#[test]
fn a_mixin_that_gains_a_second_constraint_is_reported_for_the_new_one() {
    let old = snapshot(vec![mixin("M", &["A"]), class("A"), class("B")]);
    let new = snapshot(vec![mixin("M", &["A", "B"]), class("A"), class("B")]);
    let findings = run("MIXIN_CONSTRAINT_ADDED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].facts.after.as_deref(), Some("B"));
}

#[test]
fn a_mixin_that_keeps_loosens_or_drops_its_constraint_is_not_reported() {
    let parent = class("Parent");
    let kept = snapshot(vec![mixin("M", &["Parent"]), parent.clone()]);
    let none = snapshot(vec![mixin("M", &[]), parent.clone()]);
    assert!(run("MIXIN_CONSTRAINT_ADDED", &kept, &kept).is_empty());
    assert!(run("MIXIN_CONSTRAINT_ADDED", &kept, &none).is_empty());
    let child = with_supers(class("Child"), &["Parent"]);
    let narrow = snapshot(vec![mixin("M", &["Child"]), parent.clone(), child.clone()]);
    let wide = snapshot(vec![mixin("M", &["Parent"]), parent, child]);
    assert!(run("MIXIN_CONSTRAINT_ADDED", &narrow, &wide).is_empty());
    assert_eq!(run("MIXIN_CONSTRAINT_ADDED", &wide, &narrow).len(), 1);
}

#[test]
fn a_class_that_gains_an_implements_is_not_a_mixin_constraint() {
    let old = snapshot(vec![class("C"), class("Base")]);
    let new = snapshot(vec![with_supers(class("C"), &["Base"]), class("Base")]);
    assert!(run("MIXIN_CONSTRAINT_ADDED", &old, &new).is_empty());
}

/// The mixin `Audited` whose page lists `constraint` as its superclass constraint, if any.
fn mixin_page(constraint: Option<&str>) -> Snapshot {
    let constraints = constraint.map_or(String::new(), |target| {
        format!(
            r#"<div><dl class="dl-horizontal"><dt>Superclass constraints</dt><dd><ul class="comma-separated clazz-relationships">
<li><a href="https://api.dart.dev/stable/3.13.0/dart-core/{target}-class.html">{target}</a></li>
</ul></dd></dl></div>"#
        )
    });
    let body = format!(r#"<h1><span class="kind-class">Audited</span> mixin</h1>{constraints}"#);
    let description = "API docs for the Audited mixin from the demo_lib library, for the \
        Dart programming language.";
    crate::common::snap(&[
        crate::common::library(""),
        crate::common::page(description, &body),
    ])
}

#[test]
fn a_mixin_page_that_gains_a_superclass_constraint_is_reported_once() {
    let findings = checked(&mixin_page(None), &mixin_page(Some("Object")));
    let found = about(&findings, "package:demo_lib/demo_lib.dart#Audited");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].severity, Severity::Breaking);
    assert_eq!(found[0].rule, "MIXIN_CONSTRAINT_ADDED");
    let dropped = checked(&mixin_page(Some("Object")), &mixin_page(None));
    assert!(dropped.iter().all(|f| f.rule != "MIXIN_CONSTRAINT_ADDED"));
}

fn ctor(owner: &str, name: &str, words: &[&str]) -> Symbol {
    let mut c = public(Symbol::new(
        format!("pkg.{owner}.{name}"),
        Kind::Constructor,
        name,
    ));
    c.parent = Some(format!("pkg.{owner}"));
    with_modifiers(c, words)
}

fn rows(findings: &[Finding]) -> Vec<(&str, &str)> {
    findings
        .iter()
        .map(|f| (f.rule, f.symbol.as_str()))
        .collect()
}

#[test]
fn a_class_that_becomes_sealed_is_one_row_and_not_its_hidden_constructors() {
    let old = snapshot(vec![class("C"), ctor("C", "new", &[])]);
    let new = snapshot(vec![with_modifiers(class("C"), &["sealed"])]);
    assert_eq!(
        rows(&checked(&old, &new)),
        [("CLASS_SEALED_ADDED", "pkg.C")]
    );
}

#[test]
fn a_factory_removed_as_the_class_becomes_sealed_is_still_reported() {
    let old = snapshot(vec![class("C"), ctor("C", "make", &["factory"])]);
    let new = snapshot(vec![with_modifiers(class("C"), &["sealed"])]);
    assert_eq!(
        rows(&checked(&old, &new)),
        [
            ("OBJECT_DECLARATION_REMOVED", "pkg.C.make"),
            ("CLASS_SEALED_ADDED", "pkg.C"),
        ]
    );
}

#[test]
fn a_constructor_removed_from_a_class_that_was_already_sealed_is_reported() {
    let sealed = with_modifiers(class("C"), &["sealed"]);
    let old = snapshot(vec![sealed.clone(), ctor("C", "named", &[])]);
    let new = snapshot(vec![sealed]);
    assert_eq!(
        rows(&checked(&old, &new)),
        [("OBJECT_DECLARATION_REMOVED", "pkg.C.named")]
    );
}

#[test]
fn a_mixin_that_loses_a_constraint_is_not_reported() {
    for (before, after) in [(&["A"][..], &[][..]), (&["A", "B"], &["A"])] {
        let old = snapshot(vec![mixin("M", before), class("A"), class("B")]);
        let new = snapshot(vec![mixin("M", after), class("A"), class("B")]);
        assert_eq!(rows(&checked(&old, &new)), [], "{before:?} to {after:?}");
    }
}

#[test]
fn a_mixin_that_swaps_its_constraint_is_only_the_added_constraint() {
    let old = snapshot(vec![mixin("M", &["A"]), class("A"), class("B")]);
    let new = snapshot(vec![mixin("M", &["B"]), class("A"), class("B")]);
    assert_eq!(
        rows(&checked(&old, &new)),
        [("MIXIN_CONSTRAINT_ADDED", "pkg.M")]
    );
}

#[test]
fn a_sealed_class_is_reported_whatever_else_is_said_about_the_class() {
    let old = snapshot(vec![
        with_supers(class("C"), &["Base"]),
        class("Base"),
        ctor("C", "new", &[]),
    ]);
    let new = snapshot(vec![with_modifiers(class("C"), &["sealed"]), class("Base")]);
    let findings = checked(&old, &new);
    assert_eq!(
        rows(&findings),
        [
            ("TYPE_SUPERTYPE_REMOVED", "pkg.C"),
            ("CLASS_SEALED_ADDED", "pkg.C"),
        ]
    );
}
