//! The METHOD_THROWS_ADDED breakage rule, one of the Java rules over the IR.

use super::prelude::*;
use crate::ir::rule::{Finding, Rule, SnapshotPair};
use crate::ir::schema::{IrSymbol, IrThrows, IrType};
use crate::store::db;
use anyhow::Result;
use rusqlite::Connection;
use sea_query::{Alias, Expr, ExprTrait, Order, Query, SelectStatement};
use std::collections::{BTreeSet, HashMap};

/// The unchecked exception roots and the common JDK unchecked exceptions. A type that is one of
/// these, or that extends one, needs no handler, so adding it does not break callers.
const UNCHECKED: [&str; 16] = [
    "java.lang.RuntimeException",
    "java.lang.Error",
    "java.lang.IllegalArgumentException",
    "java.lang.IllegalStateException",
    "java.lang.NullPointerException",
    "java.lang.UnsupportedOperationException",
    "java.lang.IndexOutOfBoundsException",
    "java.lang.ArithmeticException",
    "java.lang.ClassCastException",
    "java.lang.NumberFormatException",
    "java.lang.SecurityException",
    "java.lang.IllegalMonitorStateException",
    "java.lang.ArrayStoreException",
    "java.lang.NegativeArraySizeException",
    "java.util.NoSuchElementException",
    "java.util.ConcurrentModificationException",
];

/// What the rule reports under: its id, severity, category and message template.
const SPEC: RuleSpec = RuleSpec {
    id: "METHOD_THROWS_ADDED",
    severity: Severity::Breaking,
    category: Category::Added,
    message: "{kind} {symbol} {detail}",
};

/// Catches a public method that declares a checked exception the old declaration did not.
/// Example: `void write(File f)` becomes `void write(File f) throws IOException`.
/// A caller that neither catches the exception nor declares it stops compiling, so it is breaking.
/// Exceptions: an unchecked exception (a RuntimeException or an Error, or a type that extends one),
/// which needs no handler, and a type that extends an exception the method already declared,
/// since a caller that catches the supertype still compiles.
pub struct MethodThrowsAdded;

impl Rule for MethodThrowsAdded {
    fn id(&self) -> &'static str {
        SPEC.id
    }

    fn severity(&self) -> Severity {
        SPEC.severity
    }

    fn category(&self) -> Category {
        SPEC.category
    }

    fn message(&self) -> &'static str {
        SPEC.message
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let before = thrown_by_symbol(conn, pair.old)?;
        let after = thrown_by_symbol(conn, pair.new)?;
        let hits = change
            .public_pairs()
            .into_iter()
            .filter(|pair| pair.old.is_kind(SymbolKind::Method))
            .flat_map(|pair| {
                let name = pair.old.qualified();
                let old = before.get(name).map_or(&[][..], Vec::as_slice);
                let new = after.get(name).map_or(&[][..], Vec::as_slice);
                checked_additions(old, new, |exception| change.new().ancestors(exception))
                    .into_iter()
                    .map(|exception| {
                        let detail = format!("now throws {exception}, which callers must catch");
                        Hit::about(pair.old, detail)
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
        Ok(Hit::distinct(hits)
            .into_iter()
            .map(|hit| hit.placed(&change).into_finding(&SPEC))
            .collect())
    }
}

/// The exception names a declaration adds that a caller must handle: each name that the old
/// declaration does not list, that is not unchecked, and that no old exception already covers. A
/// name is covered when one of its ancestors, as `ancestors` reports them, is an old exception.
pub(crate) fn checked_additions(
    before: &[String],
    after: &[String],
    ancestors: impl Fn(&str) -> BTreeSet<String>,
) -> Vec<String> {
    after
        .iter()
        .filter(|name| !before.contains(name))
        .filter(|name| {
            let up = ancestors(name);
            let unchecked = UNCHECKED.contains(&name.as_str())
                || up.iter().any(|up| UNCHECKED.contains(&up.as_str()));
            let covered = before.iter().any(|old| up.contains(old));
            !unchecked && !covered
        })
        .cloned()
        .collect()
}

/// The exceptions every symbol of one snapshot declares, in declaration order, keyed by the
/// qualified name of the symbol. A type that the snapshot does not define is named as written.
fn thrown_by_symbol(conn: &Connection, snapshot: i64) -> Result<HashMap<String, Vec<String>>> {
    let rows = db::fetch(conn, &thrown_statement(snapshot), |row| {
        let name: Option<String> = row.get("target")?;
        let text: String = row.get("text")?;
        Ok((row.get::<_, String>("symbol")?, name.unwrap_or(text)))
    })?;
    Ok(rows
        .chunk_by(|a, b| a.0 == b.0)
        .filter_map(|group| {
            let (symbol, _) = group.first()?;
            let exceptions = group.iter().map(|(_, name)| name.clone()).collect();
            Some((symbol.clone(), exceptions))
        })
        .collect())
}

/// The query for the exceptions of every symbol in one snapshot, in symbol and position order.
fn thrown_statement(snapshot: i64) -> SelectStatement {
    Query::select()
        .expr_as(
            Expr::col((IrSymbol::Table, IrSymbol::QualifiedName)),
            Alias::new("symbol"),
        )
        .expr_as(Expr::col((IrType::Table, IrType::Text)), Alias::new("text"))
        .expr_as(
            Expr::col((IrType::Table, IrType::TargetName)),
            Alias::new("target"),
        )
        .from(IrThrows::Table)
        .inner_join(
            IrSymbol::Table,
            Expr::col((IrSymbol::Table, IrSymbol::Id))
                .equals((IrThrows::Table, IrThrows::SymbolId)),
        )
        .inner_join(
            IrType::Table,
            Expr::col((IrType::Table, IrType::Id)).equals((IrThrows::Table, IrThrows::TypeId)),
        )
        .and_where(Expr::col((IrSymbol::Table, IrSymbol::SnapshotId)).eq(snapshot))
        .order_by((IrThrows::Table, IrThrows::SymbolId), Order::Asc)
        .order_by((IrThrows::Table, IrThrows::Position), Order::Asc)
        .take()
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "method_throws_added.test.rs"]
mod tests;
