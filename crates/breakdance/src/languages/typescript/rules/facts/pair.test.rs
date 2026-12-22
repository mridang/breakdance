//! Unit tests for `pair`, kept beside the code they check.

use super::*;
use crate::ir::load::load;
use crate::ir::rule::SnapshotPair;
use crate::ir::rules::core::change::Change;
use crate::languages::typescript::rules::facts::change::TypeScriptChange;
use crate::model::{Kind, Snapshot, SourceInfo, Supertype, Symbol, TypeRef, Visibility};
use rusqlite::Connection;
use serde_json::json;

fn snapshot(symbols: Vec<Symbol>) -> Snapshot {
    Snapshot {
        schema_version: crate::model::SCHEMA_VERSION,
        language: "typescript".into(),
        package: "demo".into(),
        source: SourceInfo {
            tool: "typedoc".into(),
            tool_version: None,
            format_version: None,
        },
        symbols,
        unresolved: vec![],
    }
}

/// The paired members of two snapshots, each old member with the new member at its path.
fn paired(old: Vec<Symbol>, new: Vec<Symbol>) -> Vec<(String, bool, bool)> {
    let mut conn = Connection::open_in_memory().unwrap();
    let old = load(&mut conn, &snapshot(old)).unwrap();
    let new = load(&mut conn, &snapshot(new)).unwrap();
    let change = Change::load(&conn, SnapshotPair { old, new }).unwrap();
    change
        .paired()
        .iter()
        .map(|pair| {
            let drops = !pair.dropped_bases().is_empty();
            let retyped = pair.changed_type(|s| s.type_text()).is_some();
            (pair.old.qualified().to_string(), drops, retyped)
        })
        .collect()
}

/// Whether the property `Store.mode` changed its type between the two snapshots.
fn retyped(old: Vec<Symbol>, new: Vec<Symbol>) -> bool {
    paired(old, new)
        .iter()
        .find(|(id, _, _)| id == "Store.mode")
        .is_some_and(|(_, _, changed)| *changed)
}

fn public(id: &str, kind: Kind, parent: Option<&str>) -> Symbol {
    let mut s = Symbol::new(id, kind, id.rsplit('.').next().unwrap());
    s.parent = parent.map(String::from);
    s.visibility = Visibility::Public;
    s
}

fn class_with(relation: &str, base: &str) -> Symbol {
    let mut s = public("Store", Kind::Class, None);
    s.supertypes = vec![Supertype {
        relation: relation.into(),
        ty: TypeRef::text(base),
    }];
    s
}

fn property(ty: &str) -> Vec<Symbol> {
    let mut mode = public("Store.mode", Kind::Property, Some("Store"));
    mode.ty = Some(TypeRef::text(ty));
    vec![public("Store", Kind::Class, None), mode]
}

#[test]
fn a_removed_implements_base_of_a_class_is_not_dropped() {
    let old = vec![class_with("implements", "Labelled")];
    let new = vec![public("Store", Kind::Class, None)];
    let pairs = paired(old, new);
    assert!(!pairs.is_empty() && pairs.iter().all(|(_, drops, _)| !drops));
}

#[test]
fn a_removed_extends_base_of_a_class_is_dropped() {
    let old = vec![class_with("extends", "Base")];
    let new = vec![public("Store", Kind::Class, None)];
    assert!(paired(old, new).iter().any(|(_, drops, _)| *drops));
}

#[test]
fn a_property_typed_with_an_alias_of_its_old_type_did_not_change() {
    let mut new = property("ServeStaticMode");
    new[1].ext.insert(
        "type_alias.ServeStaticMode".into(),
        json!("\"copy\" | \"move\""),
    );
    let old = property("\"copy\" | \"move\"");
    assert!(!retyped(old, new));
}

#[test]
fn a_property_gaining_the_default_argument_of_its_alias_did_not_change() {
    let mut new = property("readonly Matcher<string>[]");
    new[1]
        .ext
        .insert("type_alias_defaults.Matcher".into(), json!(["string"]));
    let old = property("readonly Matcher[]");
    assert!(!retyped(old, new));
}

#[test]
fn a_property_gaining_an_argument_for_a_parameter_without_a_default_did_change() {
    let mut new = property("readonly Matcher<string>[]");
    new[1]
        .ext
        .insert("type_alias_defaults.Matcher".into(), json!([null]));
    let old = property("readonly Matcher[]");
    assert!(retyped(old, new));
}

#[test]
fn a_property_widened_to_a_wider_type_did_change() {
    let old = property("\"copy\" | \"move\"");
    let new = property("string");
    assert!(retyped(old, new));
}

#[test]
fn a_constructor_return_repeats_the_class_when_the_class_type_parameters_change() {
    let constructed = |returns: &str, scope: serde_json::Value| {
        let mut s = Symbol::new("Two.constructor()", Kind::Constructor, "constructor");
        s.parent = Some("Two".into());
        s.visibility = Visibility::Public;
        s.signature = Some(crate::model::Signature {
            params: vec![],
            returns: Some(TypeRef::text(returns)),
            throws: vec![],
        });
        s.ext.insert("type_scope".into(), scope);
        s
    };
    let returned = |old: Symbol, new: Symbol| {
        let mut conn = Connection::open_in_memory().unwrap();
        let class = || {
            let mut c = Symbol::new("Two", Kind::Class, "Two");
            c.visibility = Visibility::Public;
            c
        };
        let old = load(&mut conn, &snapshot(vec![class(), old])).unwrap();
        let new = load(&mut conn, &snapshot(vec![class(), new])).unwrap();
        let change = Change::load(&conn, SnapshotPair { old, new }).unwrap();
        let paired = change.paired();
        let ctor = paired
            .iter()
            .find(|p| p.old.qualified() == "Two.constructor()");
        ctor.unwrap().changed_return().is_some()
    };
    let two = || json!([["A", null], ["B", null]]);
    let one = || json!([["A", null]]);
    assert!(!returned(
        constructed("Two<A, B>", two()),
        constructed("Two<A>", one())
    ));
    assert!(returned(
        constructed("Two<A>", one()),
        constructed("Other<A>", one())
    ));
}
