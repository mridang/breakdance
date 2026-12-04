//! RETURN_TYPE_CHANGED (Griffe's ReturnChangedTypeBreakage): Griffe only reports a return
//! annotation that disappeared. Any other change of the return type counts as compatible.

use super::facts::{Comparison, Report, ReturnType};
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a return annotation that disappears, which is the only return-type change Griffe reports
/// as breaking.
/// Old: `def f() -> int`; new: `def f()`.
/// Code that uses the result as a typed value loses the type information it relied on.
/// Exceptions: any other change of the return type counts as compatible.
pub struct ReturnTypeChanged;

impl Rule for ReturnTypeChanged {
    fn id(&self) -> &'static str {
        "RETURN_TYPE_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Type
    }

    fn message(&self) -> &'static str {
        "return type of {symbol} changed: {detail}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let cmp = Comparison::load(conn, pair)?;
        let report = Report::of(self);
        let findings = cmp
            .member_pairs()
            .into_iter()
            .filter(|p| p.is_function())
            .map(|p| -> Result<Option<Finding>> {
                let old = ReturnType::load(conn, p.old.id)?;
                let new = ReturnType::load(conn, p.new.id)?;
                Ok(old
                    .vanished_detail(&new)
                    .map(|detail| report.about(p.new, &detail)))
            })
            .collect::<Result<Vec<Option<Finding>>>>()?;
        Ok(findings.into_iter().flatten().collect())
    }
}
