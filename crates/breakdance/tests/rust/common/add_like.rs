//! Shared fixtures and helpers for the Rust adapter and rule tests.

use breakdance::ir::load::load;
use breakdance::ir::rule::{Finding, Severity, SnapshotPair};
use breakdance::languages::rust::rules::rules;
use breakdance::model::{Deprecation, Snapshot, Supertype, TypeRef};
use rusqlite::Connection;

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

/// Runs the rule with this id on the two snapshots, both loaded into one database. Every finding
/// must carry the facts its change code needs, and a code the rule declares.
pub fn run(rule: &str, old: &Snapshot, new: &Snapshot) -> Vec<Finding> {
    let mut conn = Connection::open_in_memory().unwrap();
    let old_id = load(&mut conn, old).unwrap();
    let new_id = load(&mut conn, new).unwrap();
    let rules = rules();
    let found = rules.iter().find(|r| r.id() == rule).unwrap();
    let findings = found
        .check(
            &conn,
            SnapshotPair {
                old: old_id,
                new: new_id,
            },
        )
        .unwrap();
    for finding in &findings {
        let missing = finding.facts.missing();
        assert!(
            missing.is_empty(),
            "{rule}: {} lacks {missing:?}: {:?}",
            finding.symbol,
            finding.facts
        );
        assert!(
            found.codes().contains(&finding.facts.code),
            "{rule}: undeclared code {:?}",
            finding.facts.code
        );
    }
    findings
}

/// Asserts exactly one finding, of this rule, about this symbol, with this severity.
pub fn assert_one(findings: &[Finding], rule: &str, symbol: &str, severity: Severity) {
    assert_eq!(findings.len(), 1, "{rule}: {findings:?}");
    assert_eq!(findings[0].rule, rule);
    assert_eq!(findings[0].symbol, symbol);
    assert_eq!(findings[0].severity, severity);
}

/// Asserts the exact values of the named fields of a finding's facts, as the JSON every reporter
/// prints. `change` is the change code's word; the other names are the fields it reads.
pub fn assert_facts(finding: &Finding, expected: &[(&str, &str)]) {
    let json = finding.facts.json();
    for (field, value) in expected {
        assert_eq!(
            json[*field].as_str(),
            Some(*value),
            "{}: field {field} of {:?}",
            finding.rule,
            finding.facts
        );
    }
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
