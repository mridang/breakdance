//! The Ruby superclass rule: a public class whose superclass changes or disappears.

use super::ancestry::superclass;
use super::finding::finding;
use super::symbols::{matched, symbols};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::SymbolKind;
use anyhow::Result;
use rusqlite::Connection;

/// Catches a public class whose superclass changes or is removed.
///
/// Example: old `class Client < Base`, new `class Client < Other` reports `changed its superclass
/// from Base to Other`.
///
/// It breaks users because inherited methods, constants and `is_a?` checks now come from a
/// different class.
/// Exceptions: gaining a superclass where there was none, and an `Object` superclass, are not
/// reported.
pub(crate) struct SuperclassChanged;

impl Rule for SuperclassChanged {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "SUPERCLASS_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} changed its superclass from {from} to {to}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = (symbols(conn, pair.old)?, symbols(conn, pair.new)?);
        let mut out = Vec::new();
        for (o, n) in matched(&old, &new) {
            if o.kind != Some(SymbolKind::Class) {
                continue;
            }
            let Some(before) = superclass(conn, o.id)? else {
                continue;
            };
            let after = superclass(conn, n.id)?;
            if after.as_deref() != Some(before.as_str()) {
                let after_text = after.unwrap_or_else(|| "none".to_string());
                out.push(finding(
                    self,
                    o,
                    n,
                    &[("from", before.as_str()), ("to", after_text.as_str())],
                ));
            }
        }
        Ok(out)
    }
}
