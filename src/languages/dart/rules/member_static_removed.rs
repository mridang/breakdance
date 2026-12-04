//! The Dart rule that a static member of a shared type became an instance member.

use super::facts::{Facts, Hits};
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// A shared static member that is an instance member in the new snapshot, so `Type.member` stops
/// compiling.
///
/// Example: `static int size()` becomes `int size()`. Callers that use `Type.size()` stop
/// compiling.
pub struct MemberStaticRemoved;

impl Rule for MemberStaticRemoved {
    /// The stable id of the rule.
    fn id(&self) -> &'static str {
        "MEMBER_STATIC_REMOVED"
    }

    /// Every hit is breaking.
    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    /// The category of a modifier change.
    fn category(&self) -> Category {
        Category::Modifier
    }

    /// The message template.
    fn message(&self) -> &'static str {
        "public {symbol} became an instance member ({detail})"
    }

    /// Reports every shared member that is static in the old snapshot only.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let facts = Facts::load(conn, pair)?;
        let hits = facts
            .shared_public()
            .into_iter()
            .filter(|q| facts.old.has_mod(q, "static") && !facts.new.has_mod(q, "static"))
            .map(|q| facts.hit_at_new(q, "static -> instance"))
            .collect();
        Ok(Hits::new(hits).into_findings(self))
    }
}
