//! The protocol rule: a public protocol that exists on both sides gains a requirement.

use super::facts::kind_is;
use super::helpers::{all_names, finding, sides};
use super::public::Public;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::SymbolKind;
use anyhow::Result;
use rusqlite::Connection;
use std::collections::BTreeMap;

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
        crate::ir::category_table::category_of(self.id())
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
        let (old, new) = sides(conn, pair)?;
        let existed = all_names(conn, pair.old)?;
        let is_protocol = |side: &BTreeMap<String, Public>, name: &str| {
            side.get(name)
                .is_some_and(|p| kind_is(p, SymbolKind::Protocol))
        };
        let mut out = Vec::new();
        for req in new.values() {
            let is_requirement =
                kind_is(req, SymbolKind::Method) || kind_is(req, SymbolKind::Property);
            if !is_requirement || existed.contains(&req.qualified_name) {
                continue;
            }
            let Some(parent) = req.parent.as_deref() else {
                continue;
            };
            if is_protocol(&old, parent) && is_protocol(&new, parent) {
                out.push(finding(
                    self,
                    req,
                    &[("kind", &req.kind), ("symbol", &req.qualified_name)],
                ));
            }
        }
        Ok(out)
    }
}
