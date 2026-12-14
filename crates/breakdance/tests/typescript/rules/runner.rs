//! Runs one rule over two loaded snapshots for the TypeScript rule tests.

use breakdance::ir::load::load;
use breakdance::ir::rule::{Finding, Rule, SnapshotPair};
pub use breakdance::ir::taxonomy::Code;
use breakdance::model::*;
use rusqlite::Connection;

/// Runs `rule` over the two snapshots, and checks that every finding fills the fields its code
/// needs and reports a code the rule declares.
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
        assert_eq!(
            finding.facts.missing(),
            Vec::<&str>::new(),
            "{}",
            finding.rule
        );
        assert!(
            rule.codes().contains(&finding.facts.code),
            "{} reported an undeclared code",
            finding.rule
        );
    }
    findings
}
