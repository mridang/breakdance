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
    serde_json::from_value(json!({
        "schema_version": 1,
        "language": "java",
        "package": "p",
        "source": {"tool": "test", "tool_version": null, "format_version": null},
        "symbols": symbols,
        "unresolved": [],
    }))
    .expect("test snapshot")
}

/// Loads both sides into one scratch database and runs the rule on them.
pub fn run(rule: &dyn Rule, old: &Snapshot, new: &Snapshot) -> Vec<Finding> {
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

/// The symbols a run reported, in order.
pub fn reported(findings: &[Finding]) -> Vec<&str> {
    findings.iter().map(|f| f.symbol.as_str()).collect()
}
