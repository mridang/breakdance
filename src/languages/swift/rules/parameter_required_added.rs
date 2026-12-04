//! The parameter list rules: a position is removed, or a required position is added.

use super::helpers::{callable_pairs, finding, sides};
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
        let (old, new) = sides(conn, pair)?;
        let mut out = Vec::new();
        for (before, after) in callable_pairs(&old, &new) {
            for param in &after.params {
                let added = !before.params.iter().any(|p| p.position == param.position);
                if added && !param.optional && param.source_kind != "variadic" {
                    out.push(finding(
                        self,
                        after,
                        &[("symbol", &after.qualified_name), ("name", &param.name)],
                    ));
                }
            }
        }
        Ok(out)
    }
}
