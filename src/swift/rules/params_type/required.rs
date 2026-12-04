use super::super::facts::matched_params;
use super::super::helpers::{finding, sides};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// PARAMETER_CHANGED_REQUIRED catches a parameter that had a default and no longer has one.
///
/// Old: `func connect(timeout: Int = 30)`. New: `func connect(timeout: Int)`. Calls that omit
/// `timeout` stop compiling.
///
/// It breaks users because every caller that relied on the default must now pass a value.
/// Exceptions: a parameter that never had a default is not reported, and a new parameter is not
/// matched here.
pub struct ParameterChangedRequired;

impl Rule for ParameterChangedRequired {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "PARAMETER_CHANGED_REQUIRED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {symbol} parameter {name} became required"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = sides(conn, pair)?;
        let mut out = Vec::new();
        for (name, before) in &old {
            let Some(after) = new.get(name) else { continue };
            for (a, b) in matched_params(before, after) {
                if a.optional && !b.optional {
                    out.push(finding(self, after, &[("symbol", name), ("name", &b.name)]));
                }
            }
        }
        Ok(out)
    }
}
