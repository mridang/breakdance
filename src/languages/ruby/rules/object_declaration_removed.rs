//! The Ruby removal rule: a public member that is gone, unless a superclass still provides it.

use super::ancestry::reachable_through_ancestor;
use super::scope::scope_twin_of;
use super::symbols::symbols;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use crate::ir::rules::object_removed::ObjectRemoved;
use anyhow::Result;
use rusqlite::Connection;

/// Catches a public method or property that disappears from its class and is not still reachable.
///
/// Example: old `class Client; def run; end; end`, new `class Client; end` reports `public Method
/// Client#run was removed`,
/// but when `class Client < Base` and `Base` still defines `run` in the new snapshot, nothing is
/// reported.
///
/// It breaks users because every call to the removed member raises `NoMethodError`. Exceptions: a
/// member that an ancestor still
/// defines in the new snapshot, and a member that only moved to the other scope (`A#m` to `A.m`,
/// see `MEMBER_STATIC_ADDED`).
pub(crate) struct ObjectDeclarationRemoved;

impl Rule for ObjectDeclarationRemoved {
    fn category(&self) -> Category {
        Category::Removed
    }

    fn id(&self) -> &'static str {
        "OBJECT_DECLARATION_REMOVED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        ObjectRemoved.message()
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let found = ObjectRemoved.check(conn, pair)?;
        if found.is_empty() {
            return Ok(found);
        }
        let old = symbols(conn, pair.old)?;
        let new = symbols(conn, pair.new)?;
        let mut kept = Vec::new();
        for f in found {
            let f = Finding {
                rule: self.id(),
                ..f
            };
            let moved = match old.get(&f.symbol) {
                Some(row) => {
                    reachable_through_ancestor(conn, row, &new)?
                        || scope_twin_of(row, &new).is_some()
                }
                None => false,
            };
            if !moved {
                kept.push(f);
            }
        }
        Ok(kept)
    }
}
