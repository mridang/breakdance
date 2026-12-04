//! The Dart rule that the written value of a shared constant changed.

use super::facts::{Facts, Hits};
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::SymbolKind;
use anyhow::Result;
use rusqlite::Connection;

/// A constant whose written value changes. Code compiled against the old value now gets another
/// one.
///
/// Example: `const int limit = 10;` becomes `const int limit = 20;`. Code that depends on the
/// value, such as a switch case or a size, now behaves differently.
pub struct ConstantValueChanged;

impl Rule for ConstantValueChanged {
    /// The stable id of the rule.
    fn id(&self) -> &'static str {
        "CONSTANT_VALUE_CHANGED"
    }

    /// Every hit is breaking.
    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    /// The category of a value change.
    fn category(&self) -> Category {
        Category::Value
    }

    /// The message template.
    fn message(&self) -> &'static str {
        "public {symbol} changed its constant value"
    }

    /// Reports every shared constant whose written value differs between the snapshots.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let facts = Facts::load(conn, pair)?;
        let hits = facts
            .shared_public()
            .into_iter()
            .filter(|q| {
                let constant = facts.new.has_mod(q, "const")
                    || facts.new.kind(q) == Some(SymbolKind::Constant);
                constant
                    && matches!(
                        (facts.old.values.get(*q), facts.new.values.get(*q)),
                        (Some(o), Some(n)) if o != n
                    )
            })
            .map(|q| facts.hit_at_new(q, "value"))
            .collect();
        Ok(Hits::new(hits).into_findings(self))
    }
}
