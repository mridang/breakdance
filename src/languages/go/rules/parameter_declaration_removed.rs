//! The PARAMETER_DECLARATION_REMOVED rule: a public Go function or method lost trailing parameters.

use super::facts::change::Change;
use super::facts::hit::Hit;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Breaking rule: a public function or method has fewer parameters in the new snapshot.
///
/// It catches a public function or method whose new parameter list is shorter than the old one.
/// The report lists the trailing parameters that disappeared.
///
/// Example: `Open(name string, flag int)` became `Open(name string)`. The rule reports
/// `public example.com/lib.Open removed parameter flag: int`.
///
/// It breaks users because any call that passes the removed argument no longer compiles.
///
/// Exceptions: a symbol that is not a function or method is ignored, and a function whose
/// parameter count is unchanged is not reported.
pub struct ParameterDeclarationRemoved;

impl Rule for ParameterDeclarationRemoved {
    fn id(&self) -> &'static str {
        "PARAMETER_DECLARATION_REMOVED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Removed
    }

    fn message(&self) -> &'static str {
        "public {symbol} removed parameter {detail}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .public_pairs()
            .into_iter()
            .filter(|pair| {
                pair.new.is_function_or_method()
                    && pair.new.params().len() < pair.old.params().len()
            })
            .map(|pair| {
                let detail = pair.old.describe_params_from(pair.new.params().len());
                Hit::about(pair.new, detail)
            });
        Ok(hits.map(|hit| hit.into_finding(self)).collect())
    }
}
