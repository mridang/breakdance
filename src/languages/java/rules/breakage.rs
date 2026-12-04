//! The shared check of the Java breakage rules: one comparison over both sides, reported as
//! findings.

use super::facts::{Side, Sym};
use crate::ir::rule::{Finding, Rule, SnapshotPair, render};
use anyhow::Result;
use rusqlite::Connection;
use std::collections::HashSet;

/// Loads both sides of the pair, runs one comparison and reports what it finds for the rule.
pub(crate) fn run(
    rule: &dyn Rule,
    conn: &Connection,
    pair: SnapshotPair,
    compare: fn(&Side, &Side) -> Vec<String>,
) -> Result<Vec<Finding>> {
    let (old, new) = Side::pair(conn, pair)?;
    Ok(report(rule, &old, compare(&old, &new)))
}

/// Turns the symbols a rule reports into findings. A symbol reported twice is reported once. The
/// kind and the location come from the old side, where every reported symbol lives.
fn report(rule: &dyn Rule, old: &Side, hits: Vec<String>) -> Vec<Finding> {
    let mut seen = HashSet::new();
    hits.into_iter()
        .filter(|symbol| seen.insert(symbol.clone()))
        .map(|symbol| {
            let sym: Option<&Sym> = old.get(&symbol);
            let kind = sym
                .map(|s| match s.kind {
                    Some(kind) => kind.as_str().to_string(),
                    None => s.source_kind.clone(),
                })
                .unwrap_or_default();
            Finding {
                rule: rule.id(),
                severity: rule.severity(),
                message: render(rule.message(), &[("kind", &kind), ("symbol", &symbol)]),
                file: sym.and_then(|s| s.file.clone()),
                line: sym.and_then(|s| s.line),
                symbol,
            }
        })
        .collect()
}
