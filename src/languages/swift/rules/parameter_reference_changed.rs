use super::facts::Sides;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// PARAMETER_REFERENCE_CHANGED catches a parameter that starts or stops being passed `inout`.
///
/// Old: `func read(into buffer: Data)`. New: `func read(into buffer: inout Data)`. Calls that pass
/// a value rather than a variable stop compiling.
///
/// It breaks users because `inout` changes what a call must pass and whether the callee can write
/// back. Exceptions: only a parameter present on both sides, at the same position and name, is
/// compared.
pub struct ParameterReferenceChanged;

impl Rule for ParameterReferenceChanged {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::rule::Category::Modifier
    }

    fn id(&self) -> &'static str {
        "PARAMETER_REFERENCE_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {symbol} parameter {name} changed how it is passed"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let sides = Sides::load(conn, pair)?;
        Ok(sides
            .paired()
            .into_iter()
            .flat_map(|c| {
                c.matched_params()
                    .into_iter()
                    .filter(|pc| pc.reference_changed())
                    .map(move |pc| {
                        c.new().finding(
                            self,
                            &[
                                ("symbol", &c.new().qualified_name),
                                ("name", &pc.new().name),
                            ],
                        )
                    })
            })
            .collect())
    }
}
