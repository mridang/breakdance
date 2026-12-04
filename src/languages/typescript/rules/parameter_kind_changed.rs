//! PARAMETER_KIND_CHANGED: a parameter at the same position changed between rest and fixed.

use super::facts::change::Change;
use super::facts::hit::Hits;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// PARAMETER_KIND_CHANGED: a parameter at the same position changed between rest and fixed.
///
/// Example: old `join(sep: string, part: string)`, new `join(sep: string, ...parts: string[])`.
/// Why: call sites that pass a fixed number of arguments no longer match the signature.
/// Exceptions: positions where both sides have the same kind.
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
        "{symbol} parameter {detail} changed kind"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        Ok(change
            .callables()
            .into_iter()
            .flat_map(|p| p.changed_parameter_kinds())
            .collect::<Hits>()
            .findings(self))
    }
}
