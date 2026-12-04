use super::facts::Sides;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// PARAMETER_REQUIRED_CHANGED catches a parameter that had a default and no longer has one.
///
/// Old: `func connect(timeout: Int = 30)`. New: `func connect(timeout: Int)`. Calls that omit
/// `timeout` stop compiling.
///
/// It breaks users because every caller that relied on the default must now pass a value.
/// Exceptions: a parameter that never had a default is not reported, and a new parameter is not
/// matched here.
pub struct ParameterRequiredChanged;

impl Rule for ParameterRequiredChanged {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::rule::Category::Modifier
    }

    fn id(&self) -> &'static str {
        "PARAMETER_REQUIRED_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {symbol} parameter {name} became required"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let sides = Sides::load(conn, pair)?;
        Ok(sides
            .paired()
            .into_iter()
            .flat_map(|c| {
                c.matched_params()
                    .into_iter()
                    .filter(|pc| pc.became_required())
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
