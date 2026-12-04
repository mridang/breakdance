//! Shared comparisons for the Swift rules: loading both sides, pairing their symbols and building
//! findings.

use super::facts::is_callable;
use super::load::load;
use super::public::Public;
use crate::ir::rule::{Finding, Rule, SnapshotPair, render};
use crate::ir::schema::IrSymbol;
use crate::store::db;
use anyhow::Result;
use rusqlite::Connection;
use sea_query::{Expr, ExprTrait, Query};
use std::collections::{BTreeMap, HashSet};

/// Both public sides of a pair, keyed by qualified name.
pub(super) fn sides(
    conn: &Connection,
    pair: SnapshotPair,
) -> Result<(BTreeMap<String, Public>, BTreeMap<String, Public>)> {
    Ok((load(conn, pair.old)?, load(conn, pair.new)?))
}

/// Qualified names of every symbol of a snapshot, public or not.
pub(super) fn all_names(conn: &Connection, snapshot_id: i64) -> Result<HashSet<String>> {
    let mut q = Query::select();
    q.column(IrSymbol::QualifiedName)
        .from(IrSymbol::Table)
        .and_where(Expr::col(IrSymbol::SnapshotId).eq(snapshot_id));
    let names = db::fetch(conn, &q, |row| row.get::<_, String>(0))?;
    Ok(names.into_iter().collect())
}

/// A finding about a public symbol, with the rule's message filled in from `vars`.
pub(super) fn finding(rule: &dyn Rule, place: &Public, vars: &[(&str, &str)]) -> Finding {
    Finding {
        rule: rule.id(),
        severity: rule.severity(),
        symbol: place.qualified_name.clone(),
        file: place.file.clone(),
        line: place.line,
        message: render(rule.message(), vars),
    }
}

/// Public symbols present on both sides, as (old, new).
pub(super) fn pairs<'a>(
    old: &'a BTreeMap<String, Public>,
    new: &'a BTreeMap<String, Public>,
) -> Vec<(&'a Public, &'a Public)> {
    old.values()
        .filter_map(|before| new.get(&before.qualified_name).map(|after| (before, after)))
        .collect()
}

/// Pairs of callables present on both sides.
pub(super) fn callable_pairs<'a>(
    old: &'a BTreeMap<String, Public>,
    new: &'a BTreeMap<String, Public>,
) -> Vec<(&'a Public, &'a Public)> {
    pairs(old, new)
        .into_iter()
        .filter(|(_, after)| is_callable(after))
        .collect()
}
