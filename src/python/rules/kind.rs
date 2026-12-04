//! OBJECT_CHANGED_KIND (Griffe's ObjectChangedKindBreakage): a member at the same path has a
//! different Griffe kind on the two sides. Unresolved kinds are never paired, so they never match.

use super::view::{Comparison, finding};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a public member whose Griffe kind changes at the same path, such as a function that
/// becomes an attribute.
/// Old: `pkg.f` is a function; new: `pkg.f` is an attribute.
/// Callers that use the member in its old shape, such as calling it, fail once it has the new kind.
/// Exceptions: members whose kind has no Griffe equivalent are never paired, so they are never
/// compared.
pub struct ObjectChangedKind;

const MESSAGE: &str = "{symbol} changed kind ({detail})";

impl Rule for ObjectChangedKind {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "OBJECT_CHANGED_KIND"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        MESSAGE
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let cmp = Comparison::load(conn, pair)?;
        Ok(cmp
            .pairs()
            .into_iter()
            .filter(|p| p.go != p.gn)
            .map(|p| finding(self, p.new, &format!("{} -> {}", p.go, p.gn)))
            .collect())
    }
}
