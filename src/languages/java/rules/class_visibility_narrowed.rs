//! The CLASS_VISIBILITY_NARROWED breakage rule, one of the Java rules over the IR.

use super::breakage::run;
use super::common::is_type;
use super::facts::{Side, rank};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// A public type, with public ancestors, narrows to protected, package or private.
fn class_less_accessible(old: &Side, new: &Side) -> Vec<String> {
    old.symbols()
        .iter()
        .filter(|o| old.is_public(&o.qualified) && is_type(o.kind))
        .filter(|o| {
            let Some(n) = new.get(&o.qualified) else {
                return false;
            };
            match (rank(o.visibility), rank(n.visibility)) {
                (Some(ro), Some(rn)) => ro >= 2 && rn < ro,
                _ => false,
            }
        })
        .map(|o| o.qualified.clone())
        .collect()
}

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
        run(self, conn, pair, class_less_accessible)
    }
}
