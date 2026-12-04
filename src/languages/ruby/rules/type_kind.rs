//! The Ruby kind rule: a public class that becomes a module, or a module that becomes a class.

use super::finding::finding;
use super::symbols::{is_namespace, matched, symbols};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::Visibility;
use anyhow::Result;
use rusqlite::Connection;

/// Catches a public class that becomes a module, or a module that becomes a class.
///
/// Example: old `class Client`, new `module Client` reports `public Class Client became a Mixin`.
///
/// It breaks users because `Client.new` and subclassing stop working, and `include` stops working
/// when a class is used as a module.
/// Exceptions: private namespaces are skipped, and only class and module kinds are compared.
pub(crate) struct TypeKindChanged;

impl Rule for TypeKindChanged {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "TYPE_KIND_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} became a {to}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = (symbols(conn, pair.old)?, symbols(conn, pair.new)?);
        let mut out = Vec::new();
        for (o, n) in matched(&old, &new) {
            let (Some(before), Some(after)) = (o.kind, n.kind) else {
                continue;
            };
            if before != after
                && is_namespace(before)
                && is_namespace(after)
                && o.visibility != Some(Visibility::Private)
            {
                out.push(finding(self, o, n, &[("to", after.as_str())]));
            }
        }
        Ok(out)
    }
}
