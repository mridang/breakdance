//! The Dart rule that a shared type changed between class, mixin, enum and extension.

use super::facts::{Facts, Hits};
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::SymbolKind;
use anyhow::Result;
use rusqlite::Connection;

/// A type that changes between class, mixin, enum and extension under the same name. Code written
/// for the old kind stops compiling.
///
/// Example: `class Palette` becomes `enum Palette`. Code that calls `Palette()` stops compiling.
pub struct ObjectKindChanged;

impl ObjectKindChanged {
    /// True for the kinds that a type declaration can take here: class, mixin, enum and extension.
    fn is_type(kind: Option<SymbolKind>) -> bool {
        matches!(
            kind,
            Some(SymbolKind::Class | SymbolKind::Mixin | SymbolKind::Enum | SymbolKind::Extension)
        )
    }
}

impl Rule for ObjectKindChanged {
    /// The stable id of the rule.
    fn id(&self) -> &'static str {
        "OBJECT_KIND_CHANGED"
    }

    /// Every hit is breaking.
    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    /// The category of a kind change.
    fn category(&self) -> Category {
        Category::Kind
    }

    /// The message template.
    fn message(&self) -> &'static str {
        "public {symbol} changed kind to {detail}"
    }

    /// Reports every shared type whose declaration kind changed between the two type kinds.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let facts = Facts::load(conn, pair)?;
        let hits = facts
            .shared_public()
            .into_iter()
            .filter(|q| {
                let (old, new) = (facts.old.kind(q), facts.new.kind(q));
                Self::is_type(old) && Self::is_type(new) && old != new
            })
            .map(|q| facts.hit_at_new(q, facts.new.sym(q).kind_word.clone()))
            .collect();
        Ok(Hits::new(hits).into_findings(self))
    }
}
