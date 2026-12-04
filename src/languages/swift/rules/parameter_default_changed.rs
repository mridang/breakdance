//! The default rule: a parameter keeps its default, but the default expression changes.

use super::facts::Sides;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// PARAMETER_DEFAULT_CHANGED catches a parameter whose default expression changes between the
/// snapshots.
///
/// Old: `func retry(times: Int = 3)`. New: `func retry(times: Int = 5)`. Callers that omitted the
/// argument
/// get a different value without any change to their code.
///
/// It breaks users because the behaviour of an omitted argument silently changes. Exceptions: a
/// parameter that gains or loses its default is not reported here.
pub struct ParameterDefaultChanged;

impl Rule for ParameterDefaultChanged {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::rule::Category::Value
    }

    fn id(&self) -> &'static str {
        "PARAMETER_DEFAULT_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {symbol} parameter {name} default changed from {from} to {to}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let sides = Sides::load(conn, pair)?;
        Ok(sides
            .paired()
            .into_iter()
            .flat_map(|c| {
                c.matched_params().into_iter().filter_map(move |pc| {
                    let (from, to) = pc.default_change()?;
                    Some(c.new().finding(
                        self,
                        &[
                            ("symbol", &c.new().qualified_name),
                            ("name", &pc.new().name),
                            ("from", from),
                            ("to", to),
                        ],
                    ))
                })
            })
            .collect())
    }
}
