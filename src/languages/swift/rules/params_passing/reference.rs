use super::super::facts::{by_reference, matched_params};
use super::super::helpers::{finding, pairs, sides};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// PARAMETER_CHANGED_BY_REFERENCE catches a parameter that starts or stops being passed `inout`.
///
/// Old: `func read(into buffer: Data)`. New: `func read(into buffer: inout Data)`. Calls that pass
/// a value rather than a variable stop compiling.
///
/// It breaks users because `inout` changes what a call must pass and whether the callee can write
/// back. Exceptions: only a parameter present on both sides, at the same position and name, is
/// compared.
pub struct ParameterChangedByReference;

impl Rule for ParameterChangedByReference {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "PARAMETER_CHANGED_BY_REFERENCE"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {symbol} parameter {name} changed how it is passed"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = sides(conn, pair)?;
        let mut out = Vec::new();
        for (before, after) in pairs(&old, &new) {
            for (a, b) in matched_params(before, after) {
                if by_reference(a) != by_reference(b) {
                    out.push(finding(
                        self,
                        after,
                        &[("symbol", &after.qualified_name), ("name", &b.name)],
                    ));
                }
            }
        }
        Ok(out)
    }
}
