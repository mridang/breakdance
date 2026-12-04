//! The Ruby removal rule: a public member that is gone, unless a superclass still provides it.

use super::facts::symbols::Symbols;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use crate::ir::rules::object_declaration_removed as shared;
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
        shared::ObjectDeclarationRemoved.message()
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let found = shared::ObjectDeclarationRemoved.check(conn, pair)?;
        let old = Symbols::load(conn, pair.old)?;
        let new = Symbols::load(conn, pair.new)?;
        let kept: Vec<Option<Finding>> = found
            .into_iter()
            .map(|f| -> Result<Option<Finding>> {
                let moved = match old.get(&f.symbol) {
                    Some(member) => member.is_moved(conn, &new)?,
                    None => false,
                };
                Ok((!moved).then(|| Finding {
                    rule: self.id(),
                    ..f
                }))
            })
            .collect::<Result<Vec<Option<Finding>>>>()?;
        Ok(kept.into_iter().flatten().collect())
    }
}
