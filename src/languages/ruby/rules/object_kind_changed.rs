//! The Ruby kind rule: a public class that becomes a module, or a module that becomes a class.

use super::facts::symbols::Symbols;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a public class that becomes a module, or a module that becomes a class.
///
/// Example: old `class Client`, new `module Client` reports `public Class Client became a Mixin`.
///
/// It breaks users because `Client.new` and subclassing stop working, and `include` stops working
/// when a class is used as a module.
/// Exceptions: private namespaces are skipped, and only class and module kinds are compared.
pub(crate) struct ObjectKindChanged;

impl Rule for ObjectKindChanged {
    fn category(&self) -> Category {
        Category::Kind
    }

    fn id(&self) -> &'static str {
        "OBJECT_KIND_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} became a {to}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let old = Symbols::load(conn, pair.old)?;
        let new = Symbols::load(conn, pair.new)?;
        old.each_pair(&new, |c| {
            Ok(match c.new.kind() {
                Some(after) if c.changes_namespace_kind() => {
                    vec![c.finding(self, &[("to", after.as_str())])]
                }
                _ => Vec::new(),
            })
        })
    }
}
