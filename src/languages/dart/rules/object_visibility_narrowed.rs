//! The Dart rule that a public symbol became private in the new snapshot.

use super::facts::{Facts, Hits};
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::Visibility;
use anyhow::Result;
use rusqlite::Connection;

/// A public symbol that keeps its name but is no longer public. In Dart, privacy is the leading
/// underscore, so renaming a symbol to `_name` narrows it. The check starts from the old public
/// set, because the shared set holds only symbols public on both sides and would miss it.
///
/// Example: `void connect()` becomes `void _connect()`. Callers that use `connect` stop compiling.
pub struct ObjectVisibilityNarrowed;

impl Rule for ObjectVisibilityNarrowed {
    /// The stable id of the rule.
    fn id(&self) -> &'static str {
        "OBJECT_VISIBILITY_NARROWED"
    }

    /// Every hit is breaking.
    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    /// The category of a narrowing.
    fn category(&self) -> Category {
        Category::Narrowed
    }

    /// The message template.
    fn message(&self) -> &'static str {
        "public {symbol} was narrowed to {detail}"
    }

    /// Reports every old public symbol whose new visibility is not public.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let facts = Facts::load(conn, pair)?;
        let hits = facts
            .old
            .pubsym
            .iter()
            .filter_map(|q| {
                let after: Visibility = facts.new.syms.get(q)?.visibility?;
                (after != Visibility::Public)
                    .then(|| facts.hit_at_new(q, after.as_str().to_owned()))
            })
            .collect();
        Ok(Hits::new(hits).into_findings(self))
    }
}
