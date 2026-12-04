//! The parameter type and default rules: a parameter's type changes, or its default is dropped.

mod required;

use super::facts::matched_params;
use super::helpers::{finding, sides};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

pub(super) use required::ParameterChangedRequired;

/// PARAMETER_CHANGED_TYPE catches a parameter at the same position and with the same name whose
/// type changes.
///
/// Old: `func send(_ data: Data)`. New: `func send(_ data: String)`. Calls passing `Data` no longer
/// compile.
///
/// It breaks users because a caller's argument must match the declared type. Exceptions: a
/// parameter that moves to another position or changes its name is not matched, so it is not
/// reported here.
pub struct ParameterChangedType;

impl Rule for ParameterChangedType {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "PARAMETER_CHANGED_TYPE"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {symbol} parameter {name} changed type from {from} to {to}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = sides(conn, pair)?;
        let mut out = Vec::new();
        for (name, before) in &old {
            let Some(after) = new.get(name) else { continue };
            for (a, b) in matched_params(before, after) {
                if a.ty != b.ty {
                    out.push(finding(
                        self,
                        after,
                        &[
                            ("symbol", name),
                            ("name", &b.name),
                            ("from", &a.ty),
                            ("to", &b.ty),
                        ],
                    ));
                }
            }
        }
        Ok(out)
    }
}
