//! The PHP rule type: one entry of `breaking.txt`, run through the shared rule runner.

use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair, render};
use crate::languages::php::rules::check::*;
use crate::languages::php::rules::detect::*;
use crate::languages::php::rules::side::*;
use anyhow::Result;
use rusqlite::Connection;

/// One PHP rule: its id, message template and the check it runs.
pub struct PhpRule {
    pub(crate) id: &'static str,
    pub(crate) message: &'static str,
    pub(crate) check: Check,
}

impl Rule for PhpRule {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    /// The rule id, as `breaking.txt` names it.
    fn id(&self) -> &'static str {
        self.id
    }

    /// The severity of the rule; every PHP breaking change is reported with breaking severity.
    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    /// The message template of the rule.
    fn message(&self) -> &'static str {
        self.message
    }

    /// Runs the rule's check over the two snapshots of the pair and returns its findings.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let old = Side::load(conn, pair.old)?;
        let new = Side::load(conn, pair.new)?;
        Ok(detect(self.check, &old, &new)
            .into_iter()
            .map(|h| {
                let (file, line) = old
                    .get(&h.symbol)
                    .map_or((None, None), |s| (s.file.clone(), s.line));
                Finding {
                    rule: self.id,
                    severity: self.severity(),
                    message: render(
                        self.message,
                        &[("symbol", &h.symbol), ("detail", &h.detail)],
                    ),
                    symbol: h.symbol,
                    file,
                    line,
                }
            })
            .collect())
    }
}
