//! The parameter list rules: a position is removed, or a required position is added.

use super::facts::Sides;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// PARAMETER_DECLARATION_REMOVED catches a parameter position that the old callable had and the new one lacks.
///
/// Old: `func move(to x: Int, by y: Int)`. New: `func move(to x: Int)`. Calls that pass `by` no
/// longer compile.
///
/// It breaks users because each call must match the parameter list, and a removed position makes
/// the call
/// wrong. Exceptions: only callables present on both sides are compared, and a parameter kept at
/// its
/// position under the same index is not reported even when its name changes.
pub struct ParameterDeclarationRemoved;

impl Rule for ParameterDeclarationRemoved {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::rule::Category::Removed
    }

    fn id(&self) -> &'static str {
        "PARAMETER_DECLARATION_REMOVED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {symbol} parameter {name} was removed"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let sides = Sides::load(conn, pair)?;
        Ok(sides
            .paired_callables()
            .into_iter()
            .flat_map(|c| {
                c.removed_params().into_iter().map(move |p| {
                    c.new().finding(
                        self,
                        &[("symbol", &c.new().qualified_name), ("name", &p.name)],
                    )
                })
            })
            .collect())
    }
}
