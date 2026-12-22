//! The METHOD_THROWS_ADDED breakage rule, one of the Java rules over the IR.

use super::method_throws_removed::supertypes;
use super::prelude::*;
use crate::ir::rule::{Finding, Rule, SnapshotPair};
use crate::ir::rules::core::throws::thrown_by_symbol;
use anyhow::Result;
use rusqlite::Connection;
use std::collections::BTreeSet;

/// The unchecked exception roots and the common JDK unchecked exceptions. A type that is one of
/// these, or that extends one, needs no handler, so adding it does not break callers.
pub(crate) const UNCHECKED: [&str; 16] = [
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
    codes: &[Code::ErrorAdded],
    message: "{kind} {symbol} {detail}",
};

/// Catches a public method or constructor that declares a checked exception the old declaration did not.
/// Example: `void write(File f)` becomes `void write(File f) throws IOException`.
/// A caller that neither catches the exception nor declares it stops compiling, so it is breaking.
/// Exceptions: an unchecked exception (a RuntimeException or an Error, or a type that extends one),
/// which needs no handler, and a type that extends an exception the method already declared,
/// since a caller that catches the supertype still compiles, as the snapshot or the JDK table of
/// exception parents shows.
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

    fn codes(&self) -> &'static [Code] {
        SPEC.codes
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let before = thrown_by_symbol(conn, pair.old)?;
        let after = thrown_by_symbol(conn, pair.new)?;
        let hits = change
            .public_pairs()
            .into_iter()
            .filter(|pair| {
                pair.old
                    .is_any(&[SymbolKind::Method, SymbolKind::Constructor])
            })
            .flat_map(|pair| {
                let name = pair.old.qualified();
                let old = before.get(name).map_or(&[][..], Vec::as_slice);
                let new = after.get(name).map_or(&[][..], Vec::as_slice);
                checked_additions(old, new, |exception| {
                    supertypes(exception, |name| change.head().ancestors(name))
                })
                .into_iter()
                .map(|exception| {
                    let detail = format!("now throws {exception}, which callers must catch");
                    Hit::about(pair.old, detail).after(exception)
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

/// The unit tests of this module.
#[cfg(test)]
#[path = "method_throws_added.test.rs"]
mod tests;
