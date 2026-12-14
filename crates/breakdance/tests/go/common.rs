//! Shared fixtures and snapshot helpers for the Go integration tests.

use breakdance::ir::load::load;
use breakdance::ir::rule::{Finding, SnapshotPair};
use breakdance::ir::rules;
use breakdance::languages::go::parser::adapt_html;
use breakdance::model::*;
use rusqlite::Connection;

pub const HTML_LIB: &str = include_str!("../fixtures/go/samples/leakdemo-html-real/lib.html");
pub const HTML_STORE: &str = include_str!("../fixtures/go/samples/leakdemo-html-real/store.html");
pub const LIB: &str = "example.com/lib";

/// Returns the symbol with the given id, panicking when it is missing.
pub fn find<'a>(s: &'a Snapshot, id: &str) -> &'a Symbol {
    s.symbols
        .iter()
        .find(|x| x.id == id)
        .unwrap_or_else(|| panic!("missing {id}"))
}

/// Adapts the two pkg.go.dev HTML pages of the leak demo into a snapshot.
pub fn html_snap() -> Snapshot {
    adapt_html(&[HTML_LIB, HTML_STORE]).unwrap()
}

/// Every finding of the Go rules and of the complete comparison, with each side read from its
/// pkg.go.dev pages: the path `ir import --format html` and `ir check` take.
pub fn html_findings(old: &[&str], new: &[&str]) -> Vec<Finding> {
    let mut conn = Connection::open_in_memory().unwrap();
    let pair = SnapshotPair {
        old: load(&mut conn, &adapt_html(old).unwrap()).unwrap(),
        new: load(&mut conn, &adapt_html(new).unwrap()).unwrap(),
    };
    let mut findings = Vec::new();
    for rule in rules::for_language("go").unwrap() {
        let found = rule.check(&conn, pair).unwrap();
        crate::rules::assert_facts(rule.codes(), &found);
        findings.extend(found);
    }
    let unexplained = rules::unexplained("go", &conn, pair, &findings).unwrap();
    findings.extend(unexplained);
    findings
}
