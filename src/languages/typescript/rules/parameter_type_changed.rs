//! PARAMETER_TYPE_CHANGED: a parameter's declared type text changed at the same position.

use super::facts::change::Change;
use super::facts::hit::Hits;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// PARAMETER_TYPE_CHANGED: a parameter's declared type text changed at the same position.
///
/// Example: old `greet(name: string)`, new `greet(name: number)`.
/// Why: arguments that were valid for the old type stop compiling.
/// Exceptions: a widening, where the old type is assignable to the new one (for example
/// `"a" | "b"` to `string`), breaks no caller and is not reported.
pub struct ParameterTypeChanged;

impl Rule for ParameterTypeChanged {
    fn id(&self) -> &'static str {
        "PARAMETER_TYPE_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Type
    }

    fn message(&self) -> &'static str {
        "{symbol} parameter type changed: {detail}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        Ok(change
            .callables()
            .into_iter()
            .flat_map(|p| p.changed_parameter_types())
            .collect::<Hits>()
            .findings(self))
    }
}
