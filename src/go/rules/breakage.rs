//! The rule wrapper that turns a comparison of the old and new sides into breaking-change findings.

use super::hit::Hit;
use super::side::Side;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair, render};
use anyhow::Result;
use rusqlite::Connection;

/// A breaking-change rule built from an id, a message template and a comparison function.
///
/// It catches every public symbol that its comparison function reports as changed between the old
/// and the new snapshot, and emits one breaking finding for each one, with the message template
/// filled in from the hit.
///
/// Example: the old snapshot has a public function `New` and the new snapshot does not. The
/// OBJECT_REMOVED rule reports `public Function example.com/lib.New was removed`, a breaking
/// change.
///
/// It breaks users because any caller or implementer of the removed or changed symbol stops
/// compiling or behaving the same. It applies to Go only, and every Go breaking-change rule is one
/// of these.
pub(crate) struct Breakage {
    pub(crate) id: &'static str,
    pub(crate) message: &'static str,
    pub(crate) compare: fn(&Side, &Side) -> Vec<Hit>,
}

impl Rule for Breakage {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        self.id
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        self.message
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let old = Side::load(conn, pair.old)?;
        let new = Side::load(conn, pair.new)?;
        Ok((self.compare)(&old, &new)
            .into_iter()
            .map(|hit| Finding {
                rule: self.id,
                severity: Severity::Breaking,
                message: render(
                    self.message,
                    &[
                        ("kind", &hit.kind),
                        ("symbol", &hit.symbol),
                        ("detail", &hit.detail),
                    ],
                ),
                symbol: hit.symbol,
                file: hit.file,
                line: hit.line,
            })
            .collect())
    }
}
