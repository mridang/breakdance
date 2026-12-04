//! The parameter type and default rules: a parameter's type changes, or its default is dropped.

use super::facts::Sides;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// PARAMETER_TYPE_CHANGED catches a parameter at the same position and with the same name whose
/// type changes.
///
/// Old: `func send(_ data: Data)`. New: `func send(_ data: String)`. Calls passing `Data` no longer
/// compile.
///
/// It breaks users because a caller's argument must match the declared type. Exceptions: a
/// parameter that moves to another position or changes its name is not matched, so it is not
/// reported here.
pub struct ParameterTypeChanged;

impl Rule for ParameterTypeChanged {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::rule::Category::Type
    }

    fn id(&self) -> &'static str {
        "PARAMETER_TYPE_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {symbol} parameter {name} changed type from {from} to {to}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let sides = Sides::load(conn, pair)?;
        Ok(sides
            .paired()
            .into_iter()
            .flat_map(|c| {
                c.matched_params()
                    .into_iter()
                    .filter(|pc| pc.type_changed())
                    .map(move |pc| {
                        c.new().finding(
                            self,
                            &[
                                ("symbol", &c.new().qualified_name),
                                ("name", &pc.new().name),
                                ("from", &pc.old().ty),
                                ("to", &pc.new().ty),
                            ],
                        )
                    })
            })
            .collect())
    }
}
