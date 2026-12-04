//! The PARAMETER_REQUIRED_ADDED rule: a public Go function or method gained a required parameter.

use super::facts::change::Change;
use super::facts::hit::Hit;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Breaking rule: a public function or method has more parameters in the new snapshot.
///
/// It catches a public function or method whose new parameter list is longer than the old one.
/// Go has no optional parameters, so every added parameter is required. The report lists the
/// parameters that were added at the end.
///
/// Example: `Dial(addr string)` became `Dial(addr string, timeout int)`. The rule reports
/// `public example.com/lib.Dial added required parameter timeout: int`.
///
/// It breaks users because every existing call passes too few arguments and stops compiling.
///
/// Exceptions: a symbol that is not a function or method is ignored, and a function whose
/// parameter count is unchanged is not reported.
pub struct ParameterRequiredAdded;

impl Rule for ParameterRequiredAdded {
    fn id(&self) -> &'static str {
        "PARAMETER_REQUIRED_ADDED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Added
    }

    fn message(&self) -> &'static str {
        "public {symbol} added required parameter {detail}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .public_pairs()
            .into_iter()
            .filter(|pair| {
                pair.new.is_function_or_method()
                    && pair.new.params().len() > pair.old.params().len()
            })
            .map(|pair| {
                let detail = pair.new.describe_params_from(pair.old.params().len());
                Hit::about(pair.new, detail)
            });
        Ok(hits.map(|hit| hit.into_finding(self)).collect())
    }
}
