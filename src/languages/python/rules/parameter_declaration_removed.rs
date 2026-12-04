//! PARAMETER_DECLARATION_REMOVED: a parameter of a function is gone from the new function, and no
//! variadic parameter of the new function absorbs it.

use super::facts::{Comparison, ParameterChange};
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a parameter the old function accepted that the new function no longer has, and that
/// no `*args` or `**kwargs` in the new signature absorbs.
/// Old: `def f(a, b)`; new: `def f(a)`.
/// Callers that pass `b`, by keyword or by position, fail with a `TypeError`.
/// Exceptions: a removed parameter that a variadic parameter of the new signature swallows.
pub struct ParameterDeclarationRemoved;

impl Rule for ParameterDeclarationRemoved {
    fn id(&self) -> &'static str {
        "PARAMETER_DECLARATION_REMOVED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Removed
    }

    fn message(&self) -> &'static str {
        "parameter {detail} was removed from {symbol}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        Comparison::load(conn, pair)?.parameter_findings(conn, self, ParameterChange::removed)
    }
}
