//! The MEMBER_TYPE_CHANGED rule: a public Go symbol that is not callable changed its declared type.

use super::facts::change::Change;
use super::facts::hit::Hit;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Breaking rule: a public non-callable symbol now has a different declared type, or a type alias
/// became a defined type.
///
/// It catches a public variable, field, or type whose declared type text differs between the two
/// snapshots, when both sides have the same source kind and neither side is a signature. An alias
/// that became a defined type is reported too, even when the written type is the same.
///
/// Example: a public variable `Limit` was `int` and is now `int64`. The rule reports
/// `public Limit changed type: int -> int64`.
///
/// It breaks users because values of the old type no longer assign to or compare with the new one.
///
/// Exceptions: callables are left to the parameter and return rules, and symbols whose source kind
/// changed are left to OBJECT_KIND_CHANGED.
pub struct MemberTypeChanged;

impl Rule for MemberTypeChanged {
    fn id(&self) -> &'static str {
        "MEMBER_TYPE_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Type
    }

    fn message(&self) -> &'static str {
        "public {symbol} changed type: {detail}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .public_pairs()
            .into_iter()
            .filter(|pair| {
                pair.same_source_kind()
                    && !pair.old.has_signature()
                    && !pair.new.has_signature()
                    && (pair.type_changed() || pair.alias_became_defined())
            })
            .map(|pair| Hit::about(pair.new, pair.type_transition()));
        Ok(hits.map(|hit| hit.into_finding(self)).collect())
    }
}
