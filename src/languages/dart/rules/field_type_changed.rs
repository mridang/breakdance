//! The Dart rule that the written type of a shared field or attribute changed incompatibly.

use super::facts::{Facts, Hits, TypeChange};
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// A field or attribute whose written type changes so that existing code no longer fits. A
/// writable field is read and written, so both directions must hold. A read-only property only
/// needs its readers to accept the new value.
///
/// Example: `int count` becomes `String count`. Code that reads or assigns `count` as an `int`
/// stops compiling.
pub struct FieldTypeChanged;

impl Rule for FieldTypeChanged {
    /// The stable id of the rule.
    fn id(&self) -> &'static str {
        "FIELD_TYPE_CHANGED"
    }

    /// Every hit is breaking.
    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    /// The category of a type change.
    fn category(&self) -> Category {
        Category::Type
    }

    /// The message template.
    fn message(&self) -> &'static str {
        "public {symbol} changed its type {detail}"
    }

    /// Reports every shared attribute whose type change breaks its readers or its writers.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let facts = Facts::load(conn, pair)?;
        let hits = facts
            .shared_public()
            .into_iter()
            .filter_map(|q| {
                let (ot, nt) = (facts.old.attrs.get(q)?, facts.new.attrs.get(q)?);
                if ot == nt {
                    return None;
                }
                let change = TypeChange::new(ot, nt);
                let breaks = if facts.new.is_read_only(q) {
                    change.breaks_readers(&facts.hier)
                } else {
                    change.breaks_field(&facts.hier)
                };
                breaks.then(|| facts.hit_at_new(q, format!("{ot} -> {nt}")))
            })
            .collect();
        Ok(Hits::new(hits).into_findings(self))
    }
}
