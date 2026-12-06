//! Snapshot builders and the single-rule runner shared by the Swift rule tests.

use rusqlite::Connection;
use serde_json::json;
use breakdance::ir::load::load;
use breakdance::ir::rule::{Finding, SnapshotPair};
use breakdance::languages::swift::rules::rules;
use breakdance::model::{Param, ParamKind, Snapshot, Symbol, TypeRef};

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

/// The base fixture with one symbol's call-site labels replaced.
pub fn with_labels(mut snap: Snapshot, id: &str, labels: &[&str]) -> Snapshot {
    sym(&mut snap, id)
        .ext
        .insert("param_labels".into(), json!(labels));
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
