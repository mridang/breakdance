//! Shared fixtures and helpers for the Rust adapter and rule tests.

use rusqlite::Connection;
use breakdance::ir::load::load;
use breakdance::ir::rule::{Finding, Severity, SnapshotPair};
use breakdance::languages::rust::rules::rules;
use breakdance::model::{Deprecation, Snapshot, Supertype, TypeRef};

use super::*;

/// Adds a copy of the symbol `from` under a new qualified name and parent, with no modifiers,
/// supertypes, deprecation, annotations or stripped-field marker. Callers set what they need.
pub fn add_like(snap: &mut Snapshot, from: &str, id: &str, parent: &str) {
    let mut sym = symbol_mut(snap, from).clone();
    sym.id = id.to_string();
    sym.name = id.rsplit("::").next().unwrap().to_string();
    sym.parent = Some(parent.to_string());
    sym.modifiers.clear();
    sym.supertypes.clear();
    sym.deprecated = None;
    sym.ext.remove("has_stripped_fields");
    sym.annotations.clear();
    snap.symbols.push(sym);
}

pub fn deprecated() -> Option<Deprecation> {
    Some(Deprecation {
        message: None,
        since: None,
        for_removal: false,
    })
}

/// Runs the rule with this id on the two snapshots, both loaded into one database.
pub fn run(rule: &str, old: &Snapshot, new: &Snapshot) -> Vec<Finding> {
    let mut conn = Connection::open_in_memory().unwrap();
    let old_id = load(&mut conn, old).unwrap();
    let new_id = load(&mut conn, new).unwrap();
    let rules = rules();
    let found = rules.iter().find(|r| r.id() == rule).unwrap();
    found
        .check(
            &conn,
            SnapshotPair {
                old: old_id,
                new: new_id,
            },
        )
        .unwrap()
}

/// Asserts exactly one finding, of this rule, about this symbol, with this severity.
pub fn assert_one(findings: &[Finding], rule: &str, symbol: &str, severity: Severity) {
    assert_eq!(findings.len(), 1, "{rule}: {findings:?}");
    assert_eq!(findings[0].rule, rule);
    assert_eq!(findings[0].symbol, symbol);
    assert_eq!(findings[0].severity, severity);
}

pub fn extends(ty: &str) -> Supertype {
    Supertype {
        relation: "extends".into(),
        ty: TypeRef::text(ty),
    }
}

pub fn implements(ty: &str) -> Supertype {
    Supertype {
        relation: "implements".into(),
        ty: TypeRef::text(ty),
    }
}
