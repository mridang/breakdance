//! Runs one detail check over every function pair and reports each detail as a finding.

use super::load::{Param, load};
use crate::ir::rule::{Finding, Rule, SnapshotPair};
use crate::languages::python::rules::view::{Comparison, finding};
use anyhow::Result;
use rusqlite::Connection;

/// Runs one detail function over every function pair and reports each detail as a finding.
pub(super) fn check_pairs(
    rule: &impl Rule,
    conn: &Connection,
    pair: SnapshotPair,
    detail: fn(&[Param], &[Param]) -> Vec<String>,
) -> Result<Vec<Finding>> {
    let cmp = Comparison::load(conn, pair)?;
    let mut out = Vec::new();
    for p in cmp
        .pairs()
        .into_iter()
        .filter(|p| p.go == "function" && p.gn == "function")
    {
        let old = load(conn, p.old.id)?;
        let new = load(conn, p.new.id)?;
        for d in detail(&old, &new) {
            out.push(finding(rule, p.new, &d));
        }
    }
    Ok(out)
}
