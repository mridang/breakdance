//! TYPE_SUPERTYPE_REMOVED (Griffe's ClassRemovedBaseBreakage): a base class of the old class is not
//! among the bases of the new class at the same path. A base is compared by its canonical name
//! (see `Comparison::canonical_base`), so an import alias of the same target is the same base.

use super::facts::{Comparison, Report};
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a base class the old class inherited from that the new class no longer lists.
/// Old: `class C(Base)`; new: `class C:`.
/// Code that relies on `isinstance(c, Base)` or on the methods `Base` provides breaks at run time.
/// Exceptions: a base written under an import alias of the same target counts as the same base.
pub struct TypeSupertypeRemoved;

impl Rule for TypeSupertypeRemoved {
    fn id(&self) -> &'static str {
        "TYPE_SUPERTYPE_REMOVED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Supertype
    }

    fn message(&self) -> &'static str {
        "{symbol} no longer inherits from {detail}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let cmp = Comparison::load(conn, pair)?;
        let report = Report::of(self);
        let findings = cmp
            .member_pairs()
            .into_iter()
            .filter(|p| p.is_class())
            .map(|p| -> Result<Vec<Finding>> {
                let old = cmp.bases_of(conn, true, p.old)?;
                let new = cmp.bases_of(conn, false, p.new)?;
                Ok(old
                    .missing_in(&new)
                    .iter()
                    .map(|base| report.about(p.new, base))
                    .collect())
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(findings.into_iter().flatten().collect())
    }
}
