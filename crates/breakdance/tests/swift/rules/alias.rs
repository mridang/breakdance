//! A type that is renamed and kept under its old name as a typealias, and the removal of a type
//! together with its initializers.

use super::snapshots::*;
use crate::common::{lib_module, lib_page, page_findings, tokens};
use breakdance::model::{Kind, Snapshot};

const OLD: &str = "DemoLib.Old";
const OLD_INIT: &str = "DemoLib.Old.init()";
const NEW: &str = "DemoLib.New";
const NEW_INIT: &str = "DemoLib.New.init()";

fn with_type(snap: Snapshot, id: &str, name: &str, init: &str) -> Snapshot {
    let snap = add(snap, "DemoLib.Response", id, name, Kind::Struct, None);
    add(
        snap,
        "DemoLib.Response.init(status:)",
        init,
        "init",
        Kind::Constructor,
        Some(id),
    )
}

fn with_alias(snap: Snapshot, target: &str) -> Snapshot {
    let mut snap = add(snap, "DemoLib.Response", OLD, "Old", Kind::TypeAlias, None);
    sym(&mut snap, OLD).ty = Some(ty(target));
    snap
}

fn renamed_with_alias() -> Snapshot {
    with_alias(with_type(base(), NEW, "New", NEW_INIT), "New")
}

fn removed_names(old: &Snapshot, new: &Snapshot) -> Vec<String> {
    run("OBJECT_DECLARATION_REMOVED", old, new)
        .into_iter()
        .map(|f| f.facts.name)
        .collect()
}

#[test]
fn a_struct_renamed_with_a_typealias_under_the_old_name_gives_no_finding() {
    let old = with_type(base(), OLD, "Old", OLD_INIT);
    let new = renamed_with_alias();
    assert!(removed_names(&old, &new).is_empty());
    assert!(run("OBJECT_KIND_CHANGED", &old, &new).is_empty());
}

#[test]
fn a_typealias_of_a_type_without_the_initializer_still_reports_the_removed_initializer() {
    let old = with_type(base(), OLD, "Old", OLD_INIT);
    let mut new = renamed_with_alias();
    new.symbols.retain(|s| s.id != NEW_INIT);
    assert_eq!(removed_names(&old, &new), ["init"]);
}

#[test]
fn a_typealias_of_a_type_of_another_kind_still_reports_the_kind_change() {
    let old = with_type(base(), OLD, "Old", OLD_INIT);
    let mut new = renamed_with_alias();
    sym(&mut new, NEW).kind = Kind::Class;
    let finding = only(run("OBJECT_KIND_CHANGED", &old, &new));
    assert_eq!(finding.facts.before.as_deref(), Some("Struct"));
    assert_eq!(finding.facts.after.as_deref(), Some("TypeAlias"));
}

#[test]
fn a_typealias_of_a_type_that_is_not_public_still_reports_the_kind_change() {
    let old = with_type(base(), OLD, "Old", OLD_INIT);
    let mut new = renamed_with_alias();
    sym(&mut new, NEW).visibility = breakdance::model::Visibility::Internal;
    only(run("OBJECT_KIND_CHANGED", &old, &new));
}

#[test]
fn a_removed_struct_gives_one_finding_and_not_one_more_for_its_initializer() {
    let old = with_type(base(), OLD, "Old", OLD_INIT);
    assert_eq!(removed_names(&old, &base()), ["Old"]);
}

#[test]
fn a_removed_initializer_of_a_kept_struct_still_gives_one_finding() {
    let old = with_type(base(), OLD, "Old", OLD_INIT);
    let mut new = old.clone();
    new.symbols.retain(|s| s.id != OLD_INIT);
    assert_eq!(removed_names(&old, &new), ["init"]);
}

fn struct_page(name: &str) -> String {
    lib_page(
        &[name],
        "Structure",
        &tokens(&[("keyword", "struct"), ("text", " "), ("identifier", name)]),
    )
}

fn alias_page(name: &str, target: &str) -> String {
    lib_page(
        &[name],
        "Type Alias",
        &tokens(&[
            ("keyword", "typealias"),
            ("text", " "),
            ("identifier", name),
            ("text", " = "),
            ("typeIdentifier", target),
        ]),
    )
}

#[test]
fn a_renamed_struct_kept_as_an_alias_gives_no_finding_from_the_rendered_pages() {
    let old = [lib_module(), struct_page("V23Old")];
    let new = [
        lib_module(),
        struct_page("V23New"),
        alias_page("V23Old", "V23New"),
    ];
    let rows = page_findings(&old, &new);
    assert!(
        rows.is_empty(),
        "{:?}",
        rows.iter()
            .map(|f| format!("{} {}", f.rule, f.message))
            .collect::<Vec<_>>()
    );
}

#[test]
fn a_struct_replaced_by_an_alias_of_a_class_is_still_reported_from_the_rendered_pages() {
    let class_page = lib_page(
        &["V23New"],
        "Class",
        &tokens(&[
            ("keyword", "class"),
            ("text", " "),
            ("identifier", "V23New"),
        ]),
    );
    let old = [lib_module(), struct_page("V23Old")];
    let new = [lib_module(), class_page, alias_page("V23Old", "V23New")];
    assert!(!page_findings(&old, &new).is_empty());
}
