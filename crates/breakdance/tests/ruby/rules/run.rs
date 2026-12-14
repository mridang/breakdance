//! Loads both sides of a comparison into one database and runs a rule on the pair, by its
//! identifier.

use breakdance::ir::load::load;
use breakdance::ir::rule::{Finding, SnapshotPair};
use breakdance::languages::ruby::rules::rules;
use breakdance::model::Snapshot;
use rusqlite::Connection;

/// Loads both sides into one database and runs the rule with identifier `id` on the pair. Every
/// finding must fill the fields its change code needs, and carry a code the rule declares.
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
        assert!(
            finding.facts.missing().is_empty(),
            "{id}: missing facts {:?}",
            finding.facts.missing()
        );
        assert!(rule.codes().contains(&finding.facts.code));
    }
    findings
}

/// The messages of the findings, in order.
pub fn messages(findings: &[Finding]) -> Vec<&str> {
    findings.iter().map(|f| f.message.as_str()).collect()
}
