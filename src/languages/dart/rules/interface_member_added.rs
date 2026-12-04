//! The Dart rule that a public member was added to a type that others can implement.

use super::facts::{Facts, Hits};
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::{SymbolKind, Visibility};
use anyhow::Result;
use rusqlite::Connection;

/// A public instance member added to an abstract class or an interface that others can implement,
/// meaning it is not final, sealed or base. Every implementer must now provide the member.
///
/// Example: `abstract interface class Store` gains `void clear();`. Every class that implements
/// `Store` stops compiling until it adds `clear`.
pub struct InterfaceMemberAdded;

impl Rule for InterfaceMemberAdded {
    /// The stable id of the rule.
    fn id(&self) -> &'static str {
        "INTERFACE_MEMBER_ADDED"
    }

    /// Every hit is breaking.
    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    /// The category of an addition.
    fn category(&self) -> Category {
        Category::Added
    }

    /// The message template.
    fn message(&self) -> &'static str {
        "public {symbol} was added to a type that others can implement"
    }

    /// Reports every member new to the snapshot whose parent others can implement.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let facts = Facts::load(conn, pair)?;
        let new = &facts.new;
        let hits = new
            .syms
            .iter()
            .filter_map(|(q, n)| {
                if facts.old.syms.contains_key(q) {
                    return None;
                }
                let parent_q = n.parent.as_ref()?;
                let parent = new.syms.get(parent_q)?;
                let parent_is_abstract = parent.is_kind(SymbolKind::Interface)
                    || new.has_mod(parent_q, "abstract")
                    || new.has_mod(parent_q, "interface");
                let implementable = matches!(
                    parent.kind,
                    Some(SymbolKind::Class | SymbolKind::Interface | SymbolKind::Mixin)
                ) && parent_is_abstract
                    && !["final", "sealed", "base"]
                        .iter()
                        .any(|m| new.has_mod(parent_q, m))
                    && parent.visibility == Some(Visibility::Public)
                    && !parent.internal
                    && n.visibility == Some(Visibility::Public)
                    && !n.internal
                    && !["static", "const"].iter().any(|m| new.has_mod(q, m))
                    && matches!(
                        n.kind,
                        Some(SymbolKind::Method | SymbolKind::Property | SymbolKind::Field)
                    );
                implementable.then(|| n.hit(q, ""))
            })
            .collect();
        Ok(Hits::new(hits).into_findings(self))
    }
}
