//! Rust breakage rule helpers: breakage, Breakage, Hit, impl_Breakage.

use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair, render};
use anyhow::Result;
use rusqlite::Connection;

use super::*;

/// Builds one rule from its id, severity, message template and comparison function.
pub(crate) fn breakage(
    id: &'static str,
    severity: Severity,
    message: &'static str,
    compare: fn(&Side, &Side) -> Vec<Hit>,
) -> Box<dyn Rule> {
    Box::new(Breakage {
        id,
        severity,
        message,
        compare,
    })
}

/// One lint. `compare` reads both sides and returns the places where the public API changed.
pub(crate) struct Breakage {
    pub(crate) id: &'static str,
    pub(crate) severity: Severity,
    pub(crate) message: &'static str,
    pub(crate) compare: fn(&Side, &Side) -> Vec<Hit>,
}

/// One place a lint fired. `symbol` is the qualified name the message names; `detail` is the
/// lint's own words for the change.
pub(crate) struct Hit {
    pub(crate) symbol: String,
    pub(crate) detail: String,
    pub(crate) file: Option<String>,
    pub(crate) line: Option<i64>,
}

impl Rule for Breakage {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        self.id
    }

    fn severity(&self) -> Severity {
        self.severity
    }

    fn message(&self) -> &'static str {
        self.message
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let old = Side::load(conn, pair.old)?;
        let new = Side::load(conn, pair.new)?;
        Ok((self.compare)(&old, &new)
            .into_iter()
            .map(|hit| Finding {
                rule: self.id,
                severity: self.severity,
                message: render(
                    self.message,
                    &[("symbol", &hit.symbol), ("detail", &hit.detail)],
                ),
                symbol: hit.symbol,
                file: hit.file,
                line: hit.line,
            })
            .collect())
    }
}
