//! The Dart rule that a public declaration the old snapshot had is gone from the new one.

use super::facts::{Facts, Hits};
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::SymbolKind;
use anyhow::Result;
use rusqlite::Connection;

/// A public declaration that the old snapshot had and the new snapshot no longer has, matched by
/// qualified name.
///
/// Example: `class Session` is public in version 1 and removed in version 2. Code that names it
/// stops compiling. Object members such as `toString` are exempt, because removing an override
/// leaves the inherited member in place. An enum's constructors are exempt, because an enum
/// cannot be constructed outside its library.
pub struct ObjectDeclarationRemoved;

impl ObjectDeclarationRemoved {
    /// Members `Object` already declares.
    const OBJECT_MEMBERS: [&'static str; 5] =
        ["toString", "hashCode", "==", "runtimeType", "noSuchMethod"];
}

impl Rule for ObjectDeclarationRemoved {
    /// The stable id of the rule.
    fn id(&self) -> &'static str {
        "OBJECT_DECLARATION_REMOVED"
    }

    /// Every hit is breaking.
    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    /// The category of a removal.
    fn category(&self) -> Category {
        Category::Removed
    }

    /// The message template.
    fn message(&self) -> &'static str {
        "public {kind} {symbol} was removed"
    }

    /// Reports every public declaration of the old snapshot that the new one lacks.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let facts = Facts::load(conn, pair)?;
        let old = &facts.old;
        let hits = old
            .pubsym
            .iter()
            .filter_map(|q| {
                let s = old.sym(q);
                if facts.new.syms.contains_key(q) || Self::OBJECT_MEMBERS.contains(&s.name.as_str())
                {
                    return None;
                }
                let enum_ctor = s.is_kind(SymbolKind::Constructor)
                    && s.parent
                        .as_ref()
                        .and_then(|p| old.syms.get(p))
                        .is_some_and(|p| p.is_kind(SymbolKind::Enum));
                (!enum_ctor).then(|| s.hit(q, ""))
            })
            .collect();
        Ok(Hits::new(hits).into_findings(self))
    }
}
