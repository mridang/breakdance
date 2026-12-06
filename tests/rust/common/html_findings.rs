//! Helpers for the Rust tests that read two rustdoc HTML sides and run the whole check on them.

use rusqlite::Connection;
use breakdance::ir::load::load;
use breakdance::ir::rule::{Finding, SnapshotPair};
use breakdance::ir::rules;
use breakdance::languages::rust::adapt_html;

/// Every finding of the Rust rules and of the complete comparison, with each side read from its
/// rustdoc pages: the path `ir import --format html` and `ir check` take.
pub fn html_findings(old: &[&str], new: &[&str]) -> Vec<Finding> {
    let mut conn = Connection::open_in_memory().unwrap();
    let pair = SnapshotPair {
        old: load(&mut conn, &adapt_html(old).unwrap()).unwrap(),
        new: load(&mut conn, &adapt_html(new).unwrap()).unwrap(),
    };
    let mut findings = Vec::new();
    for rule in rules::for_language("rust").unwrap() {
        findings.extend(rule.check(&conn, pair).unwrap());
    }
    let unexplained = rules::unexplained("rust", &conn, pair, &findings).unwrap();
    findings.extend(unexplained);
    findings
}

/// The crate root page of the crate `name` when it has no public items: the page rustdoc writes
/// for a crate whose items are all private.
pub fn crate_root(name: &str) -> String {
    let heading = format!(r#"<div class="main-heading"><h1>Crate <span>{name}</span></h1></div>"#);
    super::rd_page("mod", name, &heading)
}

/// True when some finding is breaking.
pub fn any_breaking(findings: &[Finding]) -> bool {
    findings
        .iter()
        .any(|f| f.severity == breakdance::ir::rule::Severity::Breaking)
}
