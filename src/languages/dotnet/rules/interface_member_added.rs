//! The breakage rule for a callable member added to a type that other code implements or inherits.

use super::facts::change::Change;
use super::facts::hit::Hit;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a new callable member on an existing interface, or an abstract member on an existing
/// base type.
///
/// Old: `public interface ITransport { Task Send(); }`. New: the same interface also declares
/// `Task Close();`.
///
/// Why it breaks users: every class that implements `ITransport` now misses `Close` and no longer
/// compiles. An added abstract member in a base class breaks its subclasses in the same way.
///
/// Exceptions: a new type (its parent is not API on the old side), a static member, a member
/// with a default implementation (`default` in an interface), and a member that is not API.
pub struct InterfaceMemberAdded;

impl Rule for InterfaceMemberAdded {
    fn id(&self) -> &'static str {
        "INTERFACE_MEMBER_ADDED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Added
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} was added to a type that others implement or inherit"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        Ok(Hit::findings(change.added_obligations(), self))
    }
}
