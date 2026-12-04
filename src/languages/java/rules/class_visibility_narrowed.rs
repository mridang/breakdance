//! The CLASS_VISIBILITY_NARROWED breakage rule, one of the Java rules over the IR.

use super::facts::Change;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a public or protected type, with public containers, that narrows to a lower access
/// level.
/// Example: `public class Shape {}` becomes `class Shape {}`, which is package-private.
/// It breaks users because code outside the package that names the type no longer compiles.
/// Exceptions: types inside a non-public container, and types that were already package-private or
/// private.
pub struct ClassVisibilityNarrowed;

impl Rule for ClassVisibilityNarrowed {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::rule::Category::Narrowed
    }

    fn id(&self) -> &'static str {
        "CLASS_VISIBILITY_NARROWED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} became less accessible"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        Ok(change.report(self, change.narrowed_types()))
    }
}
