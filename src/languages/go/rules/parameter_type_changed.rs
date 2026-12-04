//! The PARAMETER_TYPE_CHANGED rule: a parameter of a public Go function or method changed type.

use super::facts::change::Change;
use super::facts::hit::Hit;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Breaking rule: a parameter of a public function or method has a different type in the new
/// snapshot, matched by its position.
///
/// It catches each parameter whose written type differs from the parameter at the same position
/// in the new signature. A parameter with no counterpart at its position is left to the removal
/// and addition rules.
///
/// Example: `Load(path string)` became `Load(path []byte)`. The rule reports
/// `public example.com/lib.Load changed parameter path: string -> []byte`.
///
/// It breaks users because callers pass values of the old type, which no longer compile.
///
/// Exceptions: a parameter whose type is unchanged is not reported, and a symbol that is not a
/// function or method is ignored.
pub struct ParameterTypeChanged;

impl Rule for ParameterTypeChanged {
    fn id(&self) -> &'static str {
        "PARAMETER_TYPE_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Type
    }

    fn message(&self) -> &'static str {
        "public {symbol} changed parameter {detail}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits: Vec<Hit> = change
            .public_pairs()
            .into_iter()
            .filter(|pair| pair.old.is_function_or_method())
            .flat_map(|pair| {
                pair.old
                    .params()
                    .iter()
                    .filter_map(move |param| {
                        pair.new
                            .parameter_at(param.position())
                            .filter(|counterpart| param.type_differs_from(counterpart))
                            .map(|counterpart| {
                                Hit::about(pair.new, param.change_detail(counterpart))
                            })
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
        Ok(hits.into_iter().map(|hit| hit.into_finding(self)).collect())
    }
}
