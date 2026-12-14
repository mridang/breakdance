//! The Ruby rule that a public method which now raises NotImplementedError became abstract.

use super::prelude::*;
use crate::ir::rule::{Finding, Rule, SnapshotPair};
use crate::ir::rules::core::throws::thrown_by_symbol;
use anyhow::Result;
use rusqlite::Connection;
use std::collections::HashMap;

/// The exception a Ruby method raises to say that a subclass must write it.
const ABSTRACT_RAISE: &str = "NotImplementedError";

/// What the rule reports under: its id, severity, category and message template.
const SPEC: RuleSpec = RuleSpec {
    id: "METHOD_NOW_ABSTRACT",
    severity: Severity::Breaking,
    category: Category::Modifier,
    codes: &[Code::ModifierAdded],
    message: "{kind} {symbol} {detail}",
};

/// METHOD_NOW_ABSTRACT: a public method that now raises NotImplementedError is abstract by
/// convention.
///
/// Example: `def doubled = count * 2` becomes `def doubled = raise NotImplementedError`, documented
/// with `@raise [NotImplementedError]`. Ruby has no abstract keyword, so the raise is the marker.
///
/// It breaks users because every subclass that inherits the method now raises at call time unless
/// it overrides the method, which is the Ruby form of METHOD_ABSTRACT_ADDED. Exceptions: a method
/// that already raised NotImplementedError, and a method that is not public on either side.
pub(crate) struct MethodNowAbstract;

impl Rule for MethodNowAbstract {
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
        let raises = |thrown: &HashMap<String, Vec<String>>, name: &str| {
            thrown
                .get(name)
                .is_some_and(|names| names.iter().any(|n| n == ABSTRACT_RAISE))
        };
        let hits = change
            .pairs_by_name(|_| true)
            .into_iter()
            .filter(|pair| !pair.old.is_private() && !pair.new.is_private())
            .filter(|pair| pair.old.is_kind(SymbolKind::Method))
            .filter(|pair| {
                let name = pair.old.qualified();
                !raises(&before, name) && raises(&after, name)
            })
            .map(|pair| {
                let detail = "is now abstract: it raises NotImplementedError, so subclasses must override it";
                Hit::about(pair.old, detail.to_string()).modifier("abstract")
            })
            .collect();
        Ok(Hit::distinct(hits)
            .into_iter()
            .map(|hit| hit.placed(&change).into_finding(&SPEC))
            .collect())
    }
}
