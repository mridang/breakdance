//! Snapshot builders and the run helper the Java rule tests share.

use breakdance::ir::load::load;
use breakdance::ir::rule::{Finding, Rule, SnapshotPair};
use breakdance::model::Snapshot;
use rusqlite::Connection;
use serde_json::{Value, json};

/// One symbol. `parent` is the container's id, `mods` the modifier words.
pub fn sym(id: &str, kind: &str, vis: &str, parent: Option<&str>, mods: &[&str]) -> Value {
    let name = id
        .rsplit(['#', '.', '$'])
        .next()
        .unwrap_or(id)
        .split('(')
        .next()
        .unwrap_or(id)
        .to_string();
    json!({
        "id": id,
        "kind": kind,
        "name": name,
        "parent": parent,
        "visibility": vis,
        "modifiers": mods,
        "type_params": [],
        "supertypes": [],
        "signature": null,
        "ty": null,
        "value": null,
        "deprecated": null,
        "internal": false,
        "docs": null,
        "annotations": [],
        "location": null,
        "ext": {},
    })
}

/// The same symbol with supertypes, each written as `extends` (or `implements`) of `targets`.
pub fn with_supers(mut symbol: Value, relation: &str, targets: &[&str]) -> Value {
    let supers: Vec<Value> = targets
        .iter()
        .map(|t| {
            json!({
                "relation": relation,
                "ty": {"text": t, "origin": "internal", "target": t, "args": [], "nullable": null}
            })
        })
        .collect();
    symbol["supertypes"] = Value::Array(supers);
    symbol
}

pub fn snapshot(symbols: Vec<Value>) -> Snapshot {
    snapshot_in("p", symbols)
}

/// A snapshot whose package is `package`, for symbols that live in it.
pub fn snapshot_in(package: &str, symbols: Vec<Value>) -> Snapshot {
    serde_json::from_value(json!({
        "schema_version": 1,
        "language": "java",
        "package": package,
        "source": {"tool": "test", "tool_version": null, "format_version": null},
        "symbols": symbols,
        "unresolved": [],
    }))
    .expect("test snapshot")
}

/// Loads both sides into one scratch database and runs the rule on them. Every finding must fill
/// the facts its code requires, and carry a code the rule declares.
pub fn run(rule: &dyn Rule, old: &Snapshot, new: &Snapshot) -> Vec<Finding> {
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
        assert!(
            finding.facts.missing().is_empty(),
            "{} leaves facts unfilled: {:?}",
            rule.id(),
            finding.facts.missing()
        );
        assert!(rule.codes().contains(&finding.facts.code));
    }
    findings
}

/// The symbols a run reported, in order.
pub fn reported(findings: &[Finding]) -> Vec<&str> {
    findings.iter().map(|f| f.symbol.as_str()).collect()
}

/// Runs every Java rule and then the complete comparison on them, as `ir check` does, and returns
/// the rule and symbol of each finding.
pub fn run_all(old: &Snapshot, new: &Snapshot) -> Vec<(String, String)> {
    let mut conn = Connection::open_in_memory().unwrap();
    let pair = SnapshotPair {
        old: load(&mut conn, old).unwrap(),
        new: load(&mut conn, new).unwrap(),
    };
    let mut findings = Vec::new();
    for rule in breakdance::ir::rules::for_language("java").unwrap() {
        findings.extend(rule.check(&conn, pair).unwrap());
    }
    let rest = breakdance::ir::rules::unexplained("java", &conn, pair, &findings).unwrap();
    findings.extend(rest);
    findings
        .into_iter()
        .map(|f| (f.rule.to_string(), f.symbol))
        .collect()
}
