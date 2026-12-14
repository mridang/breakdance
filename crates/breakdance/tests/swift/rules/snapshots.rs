//! Snapshot builders and the single-rule runner shared by the Swift rule tests.

use breakdance::ir::load::load;
use breakdance::ir::rule::{Finding, SnapshotPair};
use breakdance::languages::swift::rules::rules;
use breakdance::model::{Kind, Param, ParamKind, Snapshot, Symbol, TypeRef};
use rusqlite::Connection;
use serde_json::json;

pub const MODE: &str = "DemoLib.Mode";
pub const FAST: &str = "DemoLib.Mode.fast";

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

/// The base fixture with one symbol's kind replaced.
pub fn with_kind(mut snap: Snapshot, id: &str, kind: Kind) -> Snapshot {
    sym(&mut snap, id).kind = kind;
    snap
}

/// The base fixture with one more symbol: a copy of `like` under a new id, name, kind and parent,
/// with no modifiers, signature, type, value, type parameters or supertypes of its own.
pub fn add(
    mut snap: Snapshot,
    like: &str,
    id: &str,
    name: &str,
    kind: Kind,
    parent: Option<&str>,
) -> Snapshot {
    let mut symbol = sym(&mut snap, like).clone();
    symbol.id = id.into();
    symbol.name = name.into();
    symbol.kind = kind;
    symbol.parent = parent.map(String::from);
    symbol.modifiers.clear();
    symbol.type_params.clear();
    symbol.supertypes.clear();
    symbol.signature = None;
    symbol.ty = None;
    symbol.value = None;
    symbol.ext.clear();
    snap.symbols.push(symbol);
    snap
}

/// The enum `DemoLib.Mode` with the public case `DemoLib.Mode.fast`, in the base fixture.
pub fn with_enum_case() -> Snapshot {
    let snap = add(base(), "DemoLib.Response", MODE, "Mode", Kind::Enum, None);
    add(
        snap,
        "DemoLib.Response.status",
        FAST,
        "fast",
        Kind::EnumCase,
        Some(MODE),
    )
}

/// The one finding a run gave, for a test that expects exactly one.
pub fn only(findings: Vec<Finding>) -> Finding {
    assert_eq!(findings.len(), 1, "expected one finding");
    findings.into_iter().next().unwrap()
}

/// Loads both sides into one database and runs the rule with the given id.
pub fn run(id: &str, old: &Snapshot, new: &Snapshot) -> Vec<Finding> {
    let rule = rules().into_iter().find(|r| r.id() == id).unwrap();
    let mut conn = Connection::open_in_memory().unwrap();
    let old_id = load(&mut conn, old).unwrap();
    let new_id = load(&mut conn, new).unwrap();
    let findings = rule
        .check(
            &conn,
            SnapshotPair {
                old: old_id,
                new: new_id,
            },
        )
        .unwrap();
    for finding in &findings {
        assert_eq!(finding.facts.missing(), Vec::<&str>::new(), "{id}");
        assert!(rule.codes().contains(&finding.facts.code), "{id}");
    }
    findings
}
