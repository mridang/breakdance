//! The Ruby superclass rule: a public class whose superclass changes or disappears.

use super::facts::symbols::Symbols;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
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
pub(crate) struct ClassSuperclassChanged;

impl Rule for ClassSuperclassChanged {
    fn category(&self) -> Category {
        Category::Supertype
    }

    fn id(&self) -> &'static str {
        "CLASS_SUPERCLASS_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} changed its superclass from {from} to {to}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let old = Symbols::load(conn, pair.old)?;
        let new = Symbols::load(conn, pair.new)?;
        old.each_pair(&new, |c| {
            if c.old.kind() != Some(SymbolKind::Class) {
                return Ok(Vec::new());
            }
            let Some(before) = c.old.superclass(conn)? else {
                return Ok(Vec::new());
            };
            let after = c.new.superclass(conn)?;
            if after.as_deref() == Some(before.as_str()) {
                return Ok(Vec::new());
            }
            let after_text = after.unwrap_or_else(|| "none".to_string());
            Ok(vec![c.finding(
                self,
                &[("from", before.as_str()), ("to", after_text.as_str())],
            )])
        })
    }
}
