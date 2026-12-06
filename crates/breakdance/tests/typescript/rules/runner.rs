//! Runs one rule over two loaded snapshots for the TypeScript rule tests.

use breakdance::ir::load::load;
use breakdance::ir::rule::{Finding, Rule, SnapshotPair};
use breakdance::model::*;
use rusqlite::Connection;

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
