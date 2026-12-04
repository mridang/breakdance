//! PARAMETER_KIND_CHANGED: a parameter changes its kind in one of Griffe's incompatible directions.

use super::facts::{Comparison, ParameterChange};
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a parameter whose kind changes in one of Griffe's incompatible directions, such as
/// positional-only to keyword-only.
/// Old: `def f(a, /)`; new: `def f(*, a)`.
/// Positional calls that worked before stop binding the parameter.
/// Exceptions: changes in the other directions, and unchanged variadic parameters.
pub struct ParameterKindChanged;

impl Rule for ParameterKindChanged {
    fn id(&self) -> &'static str {
        "PARAMETER_KIND_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Signature
    }

    fn message(&self) -> &'static str {
        "parameter {detail} of {symbol} changed kind"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        Comparison::load(conn, pair)?.parameter_findings(conn, self, ParameterChange::kind_changed)
    }
}
