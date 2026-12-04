//! The parameter list rules: a position is removed, or a required position is added.

use super::facts::Sides;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// PARAMETER_REQUIRED_ADDED catches a new parameter position with no default that the old callable
/// lacked.
///
/// Old: `func fetch(id: Int)`. New: `func fetch(id: Int, cache: Bool)`. Every existing call to
/// `fetch` fails to compile.
///
/// It breaks users because existing calls do not pass the new argument. Exceptions: a defaulted
/// parameter
/// and a variadic one are optional for callers, so they are not reported.
pub struct ParameterRequiredAdded;

impl Rule for ParameterRequiredAdded {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::rule::Category::Added
    }

    fn id(&self) -> &'static str {
        "PARAMETER_REQUIRED_ADDED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {symbol} gained required parameter {name}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let sides = Sides::load(conn, pair)?;
        Ok(sides
            .paired_callables()
            .into_iter()
            .flat_map(|c| {
                c.added_params()
                    .into_iter()
                    .filter(|p| !p.optional && !p.is_variadic())
                    .map(move |p| {
                        c.new().finding(
                            self,
                            &[("symbol", &c.new().qualified_name), ("name", &p.name)],
                        )
                    })
            })
            .collect())
    }
}
