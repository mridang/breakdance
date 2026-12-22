//! The Ruby keyword rename rule tests: one row for a renamed keyword, and none of the other rows.

use super::fixtures::*;
use breakdance::ir::load::load;
use breakdance::ir::rule::SnapshotPair;
use breakdance::languages::ruby::rules::rules;
use rusqlite::Connection;

fn keywords(names: &[&str]) -> Snapshot {
    snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Public,
        names
            .iter()
            .map(|name| param(name, ModelParam::KeywordOnly, false))
            .collect(),
    )])
}

/// The rules that report anything, the complete comparison included, as `ir check` runs them.
fn reported(before: &[&str], after: &[&str]) -> Vec<String> {
    let mut conn = Connection::open_in_memory().unwrap();
    let pair = SnapshotPair {
        old: load(&mut conn, &keywords(before)).unwrap(),
        new: load(&mut conn, &keywords(after)).unwrap(),
    };
    let mut findings = Vec::new();
    for rule in rules() {
        findings.extend(rule.check(&conn, pair).unwrap());
    }
    let rest = breakdance::ir::rules::unexplained("ruby", &conn, pair, &findings).unwrap();
    findings.extend(rest);
    findings.into_iter().map(|f| f.rule.to_string()).collect()
}

#[test]
fn a_renamed_keyword_is_one_row_and_a_lone_change_keeps_its_own() {
    let cases: [(&[&str], &[&str], &[&str]); 4] = [
        (&["alpha"], &["beta"], &["NAMED_PARAMETER_RENAMED"]),
        (&["a"], &["a", "b"], &["PARAMETER_REQUIRED_ADDED"]),
        (&["a", "b"], &["a"], &["PARAMETER_DECLARATION_REMOVED"]),
        (&["a", "b"], &["b"], &["PARAMETER_DECLARATION_REMOVED"]),
    ];
    for (before, after, expected) in cases {
        assert_eq!(reported(before, after), expected, "{before:?} to {after:?}");
    }
}
