//! The default rule: a parameter keeps its default, but the default expression changes.

use super::facts::matched_params;
use super::helpers::{finding, pairs, sides};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// PARAMETER_CHANGED_DEFAULT catches a parameter whose default expression changes between the
/// snapshots.
///
/// Old: `func retry(times: Int = 3)`. New: `func retry(times: Int = 5)`. Callers that omitted the
/// argument
/// get a different value without any change to their code.
///
/// It breaks users because the behaviour of an omitted argument silently changes. Exceptions: a
/// parameter that gains or loses its default is not reported here.
pub struct ParameterChangedDefault;

impl Rule for ParameterChangedDefault {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "PARAMETER_CHANGED_DEFAULT"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {symbol} parameter {name} default changed from {from} to {to}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = sides(conn, pair)?;
        let mut out = Vec::new();
        for (before, after) in pairs(&old, &new) {
            for (a, b) in matched_params(before, after) {
                if let (Some(from), Some(to)) = (&a.default, &b.default)
                    && from != to
                {
                    out.push(finding(
                        self,
                        after,
                        &[
                            ("symbol", &after.qualified_name),
                            ("name", &b.name),
                            ("from", from),
                            ("to", to),
                        ],
                    ));
                }
            }
        }
        Ok(out)
    }
}
