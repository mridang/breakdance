//! The Dart rule that an instance member of a shared type became static.

use super::facts::{Facts, Hits};
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// A shared member that was an instance member and is now static, so `obj.member` stops
/// compiling.
///
/// Example: `int size()` becomes `static int size()`. Callers on an instance stop compiling.
pub struct MemberStaticAdded;

impl Rule for MemberStaticAdded {
    /// The stable id of the rule.
    fn id(&self) -> &'static str {
        "MEMBER_STATIC_ADDED"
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
        "public {symbol} became static ({detail})"
    }

    /// Reports every shared member that is static in the new snapshot only.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let facts = Facts::load(conn, pair)?;
        let hits = facts
            .shared_public()
            .into_iter()
            .filter(|q| facts.new.has_mod(q, "static") && !facts.old.has_mod(q, "static"))
            .map(|q| facts.hit_at_new(q, "instance -> static"))
            .collect();
        Ok(Hits::new(hits).into_findings(self))
    }
}
