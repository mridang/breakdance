mod findings;

use super::*;
use crate::ir::load::load;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::model::Snapshot;
use rusqlite::Connection;

const GO: &str = include_str!("../../../../../tests/fixtures/go/snapshots/leakdemo-go.json");
const PYTHON: &str =
    include_str!("../../../../../tests/fixtures/python/snapshots/leakdemo-python.json");

fn snapshot(text: &str) -> Snapshot {
    serde_json::from_str(text).unwrap()
}

/// Loads both sides into one database and runs the rule.
fn run(old: &Snapshot, new: &Snapshot) -> Vec<Finding> {
    let mut conn = Connection::open_in_memory().unwrap();
    let old_id = load(&mut conn, old).unwrap();
    let new_id = load(&mut conn, new).unwrap();
    ObjectDeclarationRemoved
        .check(
            &conn,
            SnapshotPair {
                old: old_id,
                new: new_id,
            },
        )
        .unwrap()
}

fn without(snap: &Snapshot, qualified: &str) -> Snapshot {
    let mut out = snap.clone();
    out.symbols.retain(|s| s.id != qualified);
    assert_eq!(
        out.symbols.len() + 1,
        snap.symbols.len(),
        "{qualified} not found"
    );
    out
}
