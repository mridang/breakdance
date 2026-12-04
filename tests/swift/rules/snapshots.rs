//! Snapshot builders and the single-rule runner shared by the Swift rule tests.

use rusqlite::Connection;
use serde_json::json;
use super_ast::ir::load::load;
use super_ast::ir::rule::{Finding, SnapshotPair};
use super_ast::languages::swift::rules::rules;
use super_ast::model::{Kind, Param, ParamKind, Snapshot, Symbol, TypeRef, Visibility as Vis};

pub const SWIFT: &str = include_str!("../../fixtures/swift/snapshots/leakdemo-swift.json");

pub fn base() -> Snapshot {
    serde_json::from_str(SWIFT).unwrap()
}

pub fn ty(text: &str) -> TypeRef {
    serde_json::from_value(json!({
        "text": text, "origin": "unknown", "target": null, "args": [], "nullable": null
    }))
    .unwrap()
}

pub fn param(name: &str, text: &str, optional: bool) -> Param {
    Param {
        name: name.into(),
        kind: ParamKind::Positional,
        ty: Some(ty(text)),
        optional,
        default: None,
    }
}

pub fn sym<'a>(snap: &'a mut Snapshot, id: &str) -> &'a mut Symbol {
    snap.symbols.iter_mut().find(|s| s.id == id).unwrap()
}

/// The base fixture with one symbol's modifiers replaced.
pub fn with_modifiers(mut snap: Snapshot, id: &str, words: &[&str]) -> Snapshot {
    sym(&mut snap, id).modifiers = words.iter().map(|w| String::from(*w)).collect();
    snap
}

/// Loads both sides into one database and runs the rule with the given id.
pub fn run(id: &str, old: &Snapshot, new: &Snapshot) -> Vec<Finding> {
    let rule = rules().into_iter().find(|r| r.id() == id).unwrap();
    let mut conn = Connection::open_in_memory().unwrap();
    let old_id = load(&mut conn, old).unwrap();
    let new_id = load(&mut conn, new).unwrap();
    rule.check(
        &conn,
        SnapshotPair {
            old: old_id,
            new: new_id,
        },
    )
    .unwrap()
}

/// A public enum `DemoLib.Level` with one case `mid`. The case is added on the new side,
/// or on both sides when `mid_existed` is set.
pub fn with_enum(mid_existed: bool) -> (Snapshot, Snapshot) {
    let mut shared = base();
    let mut level = sym(&mut shared, "DemoLib.Response").clone();
    level.id = "DemoLib.Level".into();
    level.name = "Level".into();
    level.kind = Kind::Enum;
    level.parent = None;
    level.supertypes.clear();
    let mut mid = sym(&mut shared, "DemoLib.Response.status").clone();
    mid.id = "DemoLib.Level.mid".into();
    mid.name = "mid".into();
    mid.kind = Kind::EnumCase;
    mid.parent = Some("DemoLib.Level".into());
    mid.ty = None;
    mid.visibility = Vis::Public;
    shared.symbols.push(level);
    let mut old = shared.clone();
    let mut new = shared;
    if mid_existed {
        old.symbols.push(mid.clone());
    }
    new.symbols.push(mid);
    (old, new)
}
