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

/// Runs every TypeScript rule and then the complete comparison on them, as `ir check` does, and
/// returns the rule and symbol of each finding.
pub fn run_all(old: &Snapshot, new: &Snapshot) -> Vec<(String, String)> {
    let mut conn = Connection::open_in_memory().unwrap();
    let pair = SnapshotPair {
        old: load(&mut conn, old).unwrap(),
        new: load(&mut conn, new).unwrap(),
    };
    let mut findings = Vec::new();
    for rule in breakdance::ir::rules::for_language("typescript").unwrap() {
        findings.extend(rule.check(&conn, pair).unwrap());
    }
    let rest = breakdance::ir::rules::unexplained("typescript", &conn, pair, &findings).unwrap();
    findings.extend(rest);
    findings
        .into_iter()
        .map(|f| (f.rule.to_string(), f.symbol))
        .collect()
}
