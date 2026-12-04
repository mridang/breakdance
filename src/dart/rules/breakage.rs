//! The Dart rule wrapper: it loads the facts of both snapshots, runs one comparison and renders its
//! hits as breaking findings.

use super::facts::Facts;
use super::hit::Hit;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair, render};
use anyhow::Result;
use rusqlite::Connection;

/// One Dart rule: its id, its message template and the check over the loaded facts.
#[derive(Clone, Copy)]
pub(super) struct DartRule {
    id: &'static str,
    message: &'static str,
    check: fn(&Facts) -> Vec<Hit>,
}

/// Builds one entry of the rule table from its id, its message template and its check.
pub(super) const fn rule(
    id: &'static str,
    message: &'static str,
    check: fn(&Facts) -> Vec<Hit>,
) -> DartRule {
    DartRule { id, message, check }
}

impl Rule for DartRule {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        self.id
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        self.message
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let facts = Facts::load(conn, pair)?;
        let mut hits = (self.check)(&facts);
        hits.sort();
        hits.dedup();
        Ok(hits
            .into_iter()
            .map(|h| Finding {
                rule: self.id,
                severity: Severity::Breaking,
                message: render(
                    self.message,
                    &[
                        ("kind", &h.kind),
                        ("symbol", &h.symbol),
                        ("detail", &h.detail),
                    ],
                ),
                symbol: h.symbol,
                file: h.file,
                line: h.line,
            })
            .collect())
    }
}
