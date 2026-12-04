//! PARAMETER_DEFAULT_CHANGED: a parameter's default value changed.

use super::facts::change::Change;
use super::facts::hit::Hits;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// PARAMETER_DEFAULT_CHANGED: a parameter's default value changed.
///
/// Example: old `greet(name = "world")`, new `greet(name = "there")`.
/// Why: callers that relied on the old default now get different behaviour without a compile
/// error.
/// Exceptions: a parameter that gains or loses its default is not compared here.
pub struct ParameterDefaultChanged;

impl Rule for ParameterDefaultChanged {
    fn id(&self) -> &'static str {
        "PARAMETER_DEFAULT_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Value
    }

    fn message(&self) -> &'static str {
        "{symbol} parameter default changed: {detail}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        Ok(change
            .callables()
            .into_iter()
            .flat_map(|p| p.changed_parameter_defaults())
            .collect::<Hits>()
            .findings(self))
    }
}
