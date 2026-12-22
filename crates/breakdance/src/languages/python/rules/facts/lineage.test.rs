//! Unit tests for `lineage`, kept beside the code they check.

use super::*;
use crate::ir::load::load;
use crate::ir::rule::SnapshotPair;
use crate::model::{Kind, Snapshot, SourceInfo, Supertype, Symbol as Model, TypeRef, Visibility};
use rusqlite::Connection;

/// A public symbol of the package `pkg`, with its parent when it has one.
fn public(id: &str, kind: Kind, parent: Option<&str>) -> Model {
    let name = id.rsplit('.').next().unwrap_or(id);
    let mut s = Model::new(id, kind, name);
    s.visibility = Visibility::Public;
    s.parent = parent.map(String::from);
    s
}

/// A class `pkg.<name>` that extends each of `bases`, as written.
fn class(name: &str, bases: &[&str]) -> Model {
    let mut s = public(&format!("pkg.{name}"), Kind::Class, Some("pkg"));
    s.supertypes = bases
        .iter()
        .map(|text| Supertype {
            relation: "extends".into(),
            ty: TypeRef::text(*text),
        })
        .collect();
    s
}

/// The snapshot of `pkg` that holds the classes and a function `pkg.f`.
fn snapshot(classes: Vec<Model>) -> Snapshot {
    let mut symbols = vec![public("pkg", Kind::Package, None)];
    symbols.extend(classes);
    symbols.push(public("pkg.f", Kind::Function, Some("pkg")));
    Snapshot {
        schema_version: crate::model::SCHEMA_VERSION,
        language: "python".into(),
        package: "pkg".into(),
        source: SourceInfo {
            tool: "pdoc (html)".into(),
            tool_version: None,
            format_version: None,
        },
        symbols,
        unresolved: vec![],
    }
}

/// Whether `check` holds in the lineage of the function `pkg.f`, whose old side documents the
/// classes `old` and whose new side documents the classes `new`.
fn lineage_is(old: Vec<Model>, new: Vec<Model>, check: impl Fn(&Lineage<'_>) -> bool) -> bool {
    let mut conn = Connection::open_in_memory().unwrap();
    let old = load(&mut conn, &snapshot(old)).unwrap();
    let new = load(&mut conn, &snapshot(new)).unwrap();
    let change = Change::load(&conn, SnapshotPair { old, new }).unwrap();
    let (old_f, new_f) = (
        change.base().get("pkg.f").unwrap(),
        change.head().get("pkg.f").unwrap(),
    );
    check(&Lineage::of(&change, old_f, new_f))
}

/// The same classes on both sides.
fn both(classes: &[Model], check: impl Fn(&Lineage<'_>) -> bool) -> bool {
    lineage_is(classes.to_vec(), classes.to_vec(), check)
}

#[test]
fn a_builtin_subclass_is_narrower_than_its_class() {
    assert!(both(&[], |l| l.narrower("bool", "int")));
    assert!(both(&[], |l| l.narrower("FileNotFoundError", "Exception")));
    assert!(both(&[], |l| l.narrower("builtins.ValueError", "Exception")));
}

#[test]
fn a_builtin_class_is_not_narrower_than_its_subclass() {
    assert!(!both(&[], |l| l.narrower("int", "bool")));
    assert!(!both(&[], |l| l.narrower("Exception", "ValueError")));
    assert!(!both(&[], |l| l.narrower("str", "int")));
}

#[test]
fn an_int_is_narrower_than_a_float_and_a_float_wider_than_an_int() {
    assert!(both(&[], |l| l.narrower("int", "float")));
    assert!(both(&[], |l| l.wider("int", "float")));
    assert!(!both(&[], |l| l.wider("float", "int")));
}

#[test]
fn a_documented_subclass_is_narrower_than_its_documented_base() {
    let classes = [class("Parent", &[]), class("Child", &["Parent"])];
    assert!(both(&classes, |l| l.narrower("Child", "Parent")));
    assert!(both(&classes, |l| l.wider("Child", "Parent")));
    assert!(!both(&classes, |l| l.narrower("Parent", "Child")));
}

#[test]
fn a_documented_class_reaches_its_ancestors_through_a_chain_of_bases() {
    let classes = [
        class("A", &[]),
        class("B", &["A"]),
        class("C", &["B"]),
        class("E", &["C", "ValueError"]),
    ];
    assert!(both(&classes, |l| l.narrower("C", "A")));
    assert!(both(&classes, |l| l.narrower("E", "Exception")));
    assert!(!both(&classes, |l| l.narrower("A", "C")));
}

#[test]
fn a_cycle_of_bases_ends() {
    let classes = [class("A", &["B"]), class("B", &["A"])];
    assert!(!both(&classes, |l| l.narrower("A", "int")));
}

#[test]
fn a_base_is_kept_when_the_new_class_lists_a_subclass_of_it() {
    let old = vec![class("C", &["Exception"])];
    let new = vec![class("C", &["ValueError"])];
    let mut conn = Connection::open_in_memory().unwrap();
    let (o, n) = (
        load(&mut conn, &snapshot(old)).unwrap(),
        load(&mut conn, &snapshot(new)).unwrap(),
    );
    let change = Change::load(&conn, SnapshotPair { old: o, new: n }).unwrap();
    let (old_c, new_c) = (
        change.base().get("pkg.C").unwrap(),
        change.head().get("pkg.C").unwrap(),
    );
    let lineage = Lineage::of(&change, old_c, new_c);
    assert!(lineage.kept("Exception"));
    assert!(!lineage.kept("OSError"));
    assert!(!lineage.kept("ValueError.Foo"));
}
