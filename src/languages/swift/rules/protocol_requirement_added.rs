//! The protocol rule: a public protocol that exists on both sides gains a requirement.

use super::facts::{Names, Sides};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::SymbolKind;
use anyhow::Result;
use rusqlite::Connection;

/// PROTOCOL_REQUIREMENT_ADDED catches a new method or property requirement on a public protocol.
///
/// Old: `public protocol Store { func load() }`. New: `public protocol Store { func load(); func
/// save() }`.
/// Every type that conforms to `Store` must now implement `save()`.
///
/// It breaks users because each conforming type that lacks the requirement no longer compiles.
/// Exceptions:
/// a requirement that a protocol extension supplies a default for is still reported, since the
/// default is not
/// recorded in the IR; a requirement that already existed is not reported.
pub struct ProtocolRequirementAdded;

impl Rule for ProtocolRequirementAdded {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::rule::Category::Added
    }

    fn id(&self) -> &'static str {
        "PROTOCOL_REQUIREMENT_ADDED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} was added as a requirement of a public protocol"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let sides = Sides::load(conn, pair)?;
        let existed = Names::load(conn, pair.old)?;
        Ok(sides
            .new_symbols()
            .into_iter()
            .filter(|req| req.is_method_or_property() && !existed.contains(&req.qualified_name))
            .filter(|req| {
                req.parent
                    .as_deref()
                    .is_some_and(|parent| sides.is_kind_on_both(parent, SymbolKind::Protocol))
            })
            .map(|req| {
                req.finding(
                    self,
                    &[("kind", &req.kind), ("symbol", &req.qualified_name)],
                )
            })
            .collect())
    }
}
